// Package aqayepardakht takes payments through Aqaye Pardakht, and has its
// payouts.
//
// Documentation: https://aqayepardakht.ir/api/
package aqayepardakht

import (
	"cmp"
	"context"
	"maps"
	"net/url"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Aqaye Pardakht account. What is empty comes from the
// environment: AQAYEPARDAKHT_PIN, and AQAYEPARDAKHT_ACCOUNT and
// AQAYEPARDAKHT_CODE for the status and the payouts. The pin "sandbox" pays with
// no money.
type Gateway struct {
	Name    string
	Pin     string
	Account string // the account's number
	Code    string // the account's secret
}

// New returns the account of the AQAYEPARDAKHT_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1":  pardakht.InvalidRequest,
	"-2":  pardakht.InvalidRequest,
	"-3":  pardakht.InvalidRequest,
	"-4":  pardakht.InvalidRequest,
	"-5":  pardakht.AmountOutOfRange,
	"-6":  pardakht.InvalidMerchant,
	"-7":  pardakht.InvalidRequest,
	"-8":  pardakht.PaymentNotFound,
	"-9":  pardakht.PaymentNotFound,
	"-10": pardakht.AmountMismatch,
	"-11": pardakht.MerchantInactive,
	"-12": pardakht.NotAllowed,
	"-13": pardakht.InvalidRequest,
	"-14": pardakht.NotAllowed,
	"-15": pardakht.InvalidCallbackURL,
	"-16": pardakht.InvalidCallbackURL,
	"-17": pardakht.InvalidRequest,
	"0":   pardakht.NotPaid,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "aqayepardakht"), Title: "آقای پرداخت", Kind: pardakht.Facilitator, Min: pardakht.Toman(1_000), Max: pardakht.Toman(400_000_000), Toman: true, PayerChecks: []pardakht.PayerCheck{pardakht.PayerCard}}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"PIN": &g.Pin}).
		Optional("ACCOUNT", &g.Account, "").
		Optional("CODE", &g.Code, "").
		Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"amount": order.Amount.Toman(), "callback": order.CallbackURL, "callback_method": "GET", "invoice_id": order.ID}
	for name, value := range map[string]string{"mobile": order.Mobile(), "email": order.Customer.Email, "description": order.Description} {
		if value != "" {
			body[name] = value
		}
	}
	maps.Copy(body, order.Extra)
	if card := order.Payer.Card(); card != "" {
		body["card_number"] = card
	}
	res, err := g.send(ctx, "create", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	id, page := res.Text("transid"), "https://panel.aqayepardakht.ir/startpay/"
	if g.Pin == "sandbox" {
		page += "sandbox/"
	}

	return pardakht.Payment{Token: id, RedirectURL: page + id}, nil
}

// Verify asks for the money. Its answer has no details, so the tracking code
// and the card are what the callback says.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("transid") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another transid")
		}
		if status := callback.Get("status"); status != "1" {
			return payment, pardakht.Fail(pardakht.NotPaid, status, "")
		}
		payment.TrackingCode, payment.Card = callback.Get("tracking_number"), callback.Get("cardnumber")
	}
	_, err := g.send(ctx, "verify", map[string]any{"amount": payment.Amount.Toman(), "transid": payment.Token})
	if err != nil {
		if callback == nil && pardakht.CodeOf(err) == pardakht.NotPaid {
			// The customer may still be at the bank.
			err = pardakht.Fail(pardakht.InProgress, "0", "")
		}
		if e, ok := err.(*pardakht.Error); !ok || e.BankCode != "2" {
			return payment, err
		}
		payment.AlreadyVerified = true
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = cmp.Or(payment.TrackingCode, payment.Token)

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, method string, body map[string]any) (pardakht.Response, error) {
	body["pin"] = g.Pin
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://panel.aqayepardakht.ir/api/v2/" + method, JSON: body})
	if err != nil {
		return res, err
	}
	if code := res.Text("code"); res.Text("status") != "success" || method == "verify" && code != "1" {
		return res, res.Fail(codes, code, res.Text("message"))
	}

	return res, nil
}
