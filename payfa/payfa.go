// Package payfa takes payments through Payfa.
//
// This follows the packages that work with it.
package payfa

import (
	"cmp"
	"context"
	"maps"
	"net/url"
	"strconv"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Payfa gateway. What is empty comes from the environment:
// PAYFA_API_KEY.
type Gateway struct {
	Name   string
	APIKey string
}

// New returns the gateway of the PAYFA_ variables.
func New() *Gateway { return &Gateway{} }

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "payfa"), Title: "پی‌فا", Kind: pardakht.Facilitator}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"API_KEY": &g.APIKey}).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"amount": order.Amount, "callbackUrl": order.CallbackURL, "invoiceId": order.ID}
	if order.Customer.Mobile != "" {
		body["mobileNumber"] = order.Customer.Mobile
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "Request", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("paymentId")

	return pardakht.Payment{Token: token, RedirectURL: "https://payment.payfa.ir/v2/api/Transaction/Pay/" + token}, nil
}

// Verify asks for the money. The amount is the one that the payment was
// registered with, and Payfa doesn't always repeat it.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil && callback.Get("paymentId") != payment.Token {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another paymentId")
	}
	res, err := g.send(ctx, "Verify/"+url.PathEscape(payment.Token), map[string]any{})
	if err != nil {
		return payment, err
	}
	if res.Text("amount") != "" {
		if err := payment.Took(pardakht.Rial(res.Int("amount"))); err != nil {
			return payment, err
		}
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("transactionId")
	payment.Card = res.Text("cardNumber")

	return payment, nil
}

// send returns an answer with status 200. Payfa's errors have no other code.
func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Response, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:    "https://payment.payfa.com/v2/api/Transaction/" + path,
		Client: httpclient.AcceptJSON().Header("X-API-Key", g.APIKey),
		JSON:   body,
	})
	if err == nil && (res.Status != 200 || cmp.Or(res.Text("paymentId"), res.Text("transactionId")) == "") {
		err = res.Fail(nil, strconv.Itoa(res.Status), cmp.Or(res.Text("title"), res.Text("message")))
	}

	return res, err
}
