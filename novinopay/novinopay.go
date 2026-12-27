// Package novinopay takes payments through NovinoPay.
//
// Documentation: https://novinopay.com/docs
package novinopay

import (
	"cmp"
	"context"
	"maps"
	"net/url"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one NovinoPay account. What is empty comes from the environment:
// NOVINOPAY_MERCHANT_ID. The merchant "test" pays with no money.
type Gateway struct {
	Name       string
	MerchantID string
}

// New returns the account of the NOVINOPAY_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1":   pardakht.InvalidRequest,
	"-101": pardakht.InvalidMerchant,
	"-102": pardakht.InvalidIP,
	"-103": pardakht.InvalidCallbackURL,
	"-104": pardakht.AmountOutOfRange,
	"-105": pardakht.AmountOutOfRange,
	"-106": pardakht.InvalidRequest,
	"-107": pardakht.InvalidRequest,
	"-108": pardakht.GatewayError,
	"-109": pardakht.PaymentNotFound,
	"-110": pardakht.AmountMismatch,
	"-111": pardakht.InProgress,
	"-112": pardakht.NotPaid,
	"-113": pardakht.VerifyExpired,
	"-114": pardakht.InvalidState,
	"-115": pardakht.VerifyExpired,
	"-116": pardakht.NotPaid,
	"-117": pardakht.InvalidRequest,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "novinopay"), Title: "نوینو", Kind: pardakht.Facilitator, Min: pardakht.Rial(20_000), Max: pardakht.Rial(4_000_000_000), PayerChecks: []pardakht.PayerCheck{pardakht.PayerCard}}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"MERCHANT_ID": &g.MerchantID}).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"amount": order.Amount, "callback_url": order.CallbackURL, "callback_method": "GET", "invoice_id": order.ID}
	customer := order.Customer
	for name, value := range map[string]string{"description": order.Description, "name": customer.Name, "mobile": order.Mobile(), "email": customer.Email} {
		if value != "" {
			body[name] = value
		}
	}
	maps.Copy(body, order.Extra)
	if card := order.Payer.Card(); card != "" {
		body["card_pan"] = card
	}
	res, err := g.send(ctx, "request", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: res.Text("data", "authority"), RedirectURL: res.Text("data", "payment_url")}, nil
}

// Verify asks for the money, within 10 minutes of the payment.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("Authority") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another Authority")
		}
		if status := callback.Get("PaymentStatus"); status != "OK" {
			return payment, pardakht.Fail(pardakht.NotPaid, status, "")
		}
	}
	res, err := g.send(ctx, "verification", map[string]any{"amount": payment.Amount, "authority": payment.Token})
	if err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("data", "ref_id")
	payment.Reference = res.Text("data", "trans_id")
	payment.Card = res.Text("data", "card_pan")
	payment.AlreadyVerified = res.Text("status") == "101"

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, method string, body map[string]any) (pardakht.Response, error) {
	body["merchant_id"] = g.MerchantID
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://api.novinopay.com/payment/ipg/v2/" + method, JSON: body})
	if err != nil {
		return res, err
	}
	if status := res.Text("status"); status != "100" && (method != "verification" || status != "101") {
		return res, res.Fail(codes, status, res.Text("message"))
	}

	return res, nil
}
