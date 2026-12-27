// Package vandar takes payments through Vandar, and gives refunds, payouts, and
// inquiries with its business API.
//
// Documentation: https://docs.vandar.io
package vandar

import (
	"cmp"
	"context"
	"maps"
	"net/url"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Vandar account. What is empty comes from the environment:
// VANDAR_API_KEY for payments, and VANDAR_BUSINESS and VANDAR_REFRESH_TOKEN for
// the rest. One of the two is enough.
type Gateway struct {
	Name   string
	APIKey string
	// Business is the business's English name in Vandar's panel.
	Business string
	// RefreshToken is the first one, from the panel. Vandar replaces it at each
	// use, and it ends after 10 days without one. The newest is in the cache, so
	// use a cache that all servers share and that keeps its data.
	RefreshToken string
}

// New returns the account of the VANDAR_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"IPG_TRANSACTION_AMOUNT_LIMIT_EXCEEDED":       pardakht.AmountOutOfRange,
	"IPG_DAILY_TRANSACTION_COUNT_LIMIT_EXCEEDED":  pardakht.NotAllowed,
	"IPG_DAILY_TRANSACTION_AMOUNT_LIMIT_EXCEEDED": pardakht.NotAllowed,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	kind := pardakht.Facilitator
	if g.APIKey == "" {
		kind = pardakht.Services
	}

	return pardakht.Info{Name: cmp.Or(g.Name, "vandar"), Title: "وندار", Kind: kind, Min: pardakht.Rial(1_000), PayerChecks: []pardakht.PayerCheck{pardakht.PayerNationalCode, pardakht.PayerCards}, HashesCards: true}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).RequireAny(
		map[string]*string{"API_KEY": &g.APIKey},
		map[string]*string{"BUSINESS": &g.Business, "REFRESH_TOKEN": &g.RefreshToken},
	).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	payer := order.Payer
	if payer.NationalCode != "" && order.Mobile() == "" {
		return pardakht.Payment{}, pardakht.Fail(pardakht.InvalidRequest, "", "Vandar checks the national code only with the payer's mobile")
	}
	if len(payer.Cards) > 10 {
		return pardakht.Payment{}, pardakht.Fail(pardakht.InvalidRequest, "", "Vandar takes at most 10 cards")
	}
	body := map[string]any{"amount": order.Amount, "callback_url": order.CallbackURL, "factorNumber": order.ID}
	if order.Mobile() != "" {
		body["mobile_number"] = order.Mobile()
	}
	if order.Description != "" {
		body["description"] = order.Description
	}
	maps.Copy(body, order.Extra)
	if payer.NationalCode != "" {
		body["national_code"] = payer.NationalCode
	}
	if len(payer.Cards) > 0 {
		body["valid_card_number"] = payer.Cards
	}
	res, err := g.send(ctx, "send", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	if res.Text("status") != "1" {
		return pardakht.Payment{}, fail(res)
	}
	token := res.Text("token")

	return pardakht.Payment{Token: token, RedirectURL: "https://ipg.vandar.io/v4/" + token}, nil
}

// Verify asks for the money, within 20 minutes of the payment. Vandar answers
// a verify only once, so the transaction comes first and tells whether an
// earlier one was lost.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("token") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another token")
		}
		if status := callback.Get("payment_status"); status != "OK" {
			return payment, pardakht.Fail(pardakht.NotPaid, status, "")
		}
	}
	res, err := g.send(ctx, "transaction", map[string]any{"token": payment.Token})
	if err != nil {
		return payment, err
	}
	switch code := res.Text("code"); code {
	case "1", "2":
		// The amount has the fee too when the customer pays it.
		if res.Int("amount") < payment.Amount.Rial() {
			return payment, pardakht.Fail(pardakht.AmountMismatch, "", "the payment is of "+res.Text("amount"))
		}
		payment.AlreadyVerified = code == "2"
	case "3":
		return payment, pardakht.Fail(pardakht.VerifyExpired, code, res.Text("message"))
	case "4":
		return payment, pardakht.Fail(pardakht.NotPaid, code, res.Text("message"))
	default:
		return payment, fail(res)
	}
	payment.TrackingCode = res.Text("transId")
	payment.Reference = cmp.Or(res.Text("trackingCode"), res.Text("refnumber"))
	payment.Card = res.Text("cardNumber")
	payment.CardHash = cmp.Or(res.Text("cid"), res.Text("CID"))

	if !payment.AlreadyVerified {
		if res, err = g.send(ctx, "verify", map[string]any{"token": payment.Token}); err != nil {
			return payment, err
		}
		if res.Text("status") != "1" {
			return payment, fail(res)
		}
	}
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "transaction", map[string]any{"token": payment.Token})
	if err != nil {
		return payment, err
	}
	switch res.Text("code") {
	case "1":
		payment.Status = pardakht.StatusPending
	case "2":
		payment.Status = pardakht.StatusPaid
	case "3", "4":
		payment.Status = pardakht.StatusFailed
	default:
		return payment, fail(res)
	}

	return payment, nil
}

func fail(res pardakht.Response) error {
	message := res.Text("message")
	if errors := res.List("errors"); message == "" && len(errors) > 0 {
		message = errors[0].Text()
	}
	code := res.Text("code")
	if code == "0" {
		return pardakht.Fail(pardakht.PaymentNotFound, code, message)
	}

	return res.Fail(codes, code, message)
}

func (g *Gateway) send(ctx context.Context, method string, body map[string]any) (pardakht.Response, error) {
	body["api_key"] = g.APIKey

	return pardakht.Send(ctx, pardakht.Request{URL: "https://ipg.vandar.io/api/v4/" + method, JSON: body})
}
