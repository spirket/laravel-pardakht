// Package shepa takes payments through Shepa.
//
// Documentation: https://shepa.com/doc/rial-gateway/
package shepa

import (
	"cmp"
	"context"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Shepa account. What is empty comes from the environment:
// SHEPA_API_KEY, and SHEPA_SANDBOX for tests.
type Gateway struct {
	Name    string
	APIKey  string
	Sandbox bool
}

// New returns the account of the SHEPA_ variables.
func New() *Gateway { return &Gateway{} }

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "shepa"), Title: "شپا", Kind: pardakht.Facilitator}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	settings := pardakht.ReadSettings(env, g.Info().Name)
	g.Sandbox = g.Sandbox || settings.Bool("SANDBOX")

	return settings.Require(map[string]*string{"API_KEY": &g.APIKey}).Err()
}

func (g *Gateway) host() string {
	if g.Sandbox {
		return "https://sandbox.shepa.com"
	}

	return "https://merchant.shepa.com"
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := g.send(ctx, "token", pardakht.Request{Form: pardakht.Form(map[string]string{
		"api":         g.APIKey,
		"amount":      strconv.FormatInt(order.Amount.Rial(), 10),
		"callback":    order.CallbackURL,
		"mobile":      order.Customer.Mobile,
		"email":       order.Customer.Email,
		"description": order.Description,
	}, order.Extra)})
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("token")

	return pardakht.Payment{Token: token, RedirectURL: g.host() + "/v1/" + token}, nil
}

// Verify asks for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("token") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another token")
		}
		if status := callback.Get("status"); status != "success" {
			return payment, pardakht.Fail(pardakht.NotPaid, status, "")
		}
	}
	res, err := g.send(ctx, "verify", pardakht.Request{JSON: map[string]any{"api": g.APIKey, "token": payment.Token, "amount": payment.Amount}})
	if err != nil {
		return payment, err
	}
	if err := payment.Took(pardakht.Rial(res.Int("amount"))); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("refid")
	payment.Reference = res.Text("transaction_id")
	payment.Card = res.Text("card_pan")

	return payment, nil
}

// Refund gives back all or a part of a payment, from the balance of the refund
// service, which Shepa turns on.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	if payment.Reference == "" {
		return refund, pardakht.Fail(pardakht.InvalidState, "", "the payment has no Reference, so it was not verified")
	}
	res, err := pardakht.Send(ctx, pardakht.Request{URL: g.host() + "/api/v1/refund-transaction", JSON: map[string]any{
		"api":            g.APIKey,
		"amount":         refund.Amount,
		"transaction_id": payment.Reference,
	}})
	if err != nil {
		return refund, err
	}
	if !res.True("success") {
		return refund, fail(res)
	}
	refund.Status, refund.TrackingCode = pardakht.StatusRefundPending, res.Text("result")

	return refund, nil
}

// RefundStatus fails, because Shepa has no call for it.
func (g *Gateway) RefundStatus(_ context.Context, _ pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	return refund, pardakht.Fail(pardakht.Unsupported, "", "look for the refund in Shepa's panel")
}

// send returns what is under "result".
func (g *Gateway) send(ctx context.Context, path string, request pardakht.Request) (pardakht.Body, error) {
	request.URL = g.host() + "/api/v1/" + path
	res, err := pardakht.Send(ctx, request)
	if err != nil {
		return pardakht.Body{}, err
	}
	if res.Text("result", "token") == "" && res.Text("result", "refid") == "" {
		return pardakht.Body{}, fail(res)
	}

	return res.At("result"), nil
}

// fail returns an error without a code, because Shepa has none.
func fail(res pardakht.Response) error {
	message := cmp.Or(res.Text("error"), res.Text("message"))
	for _, text := range append(res.List("error"), res.List("errors")...) {
		message = cmp.Or(message, text.Text())
	}

	return res.Fail(nil, "", message)
}
