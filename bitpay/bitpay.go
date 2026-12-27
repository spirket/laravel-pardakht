// Package bitpay takes payments through BitPay.ir.
//
// This follows the packages that work with it, which agree on its service.
package bitpay

import (
	"cmp"
	"context"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

const host = "https://bitpay.ir/payment/"

// Gateway is one BitPay account. What is empty comes from the environment:
// BITPAY_API_KEY.
type Gateway struct {
	Name   string
	APIKey string
}

// New returns the account of the BITPAY_ variables.
func New() *Gateway { return &Gateway{} }

var (
	startCodes = map[string]pardakht.Code{
		"-1": pardakht.InvalidCredentials,
		"-2": pardakht.AmountOutOfRange,
		"-3": pardakht.InvalidCallbackURL,
		"-4": pardakht.InvalidMerchant,
		"-5": pardakht.GatewayError,
	}
	codes = map[string]pardakht.Code{
		"-1": pardakht.InvalidCredentials,
		"-2": pardakht.InvalidRequest,
		"-3": pardakht.InvalidRequest,
		"-4": pardakht.NotPaid,
	}
)

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "bitpay"), Title: "بیت‌پی", Kind: pardakht.Facilitator, Min: pardakht.Rial(1_000)}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"API_KEY": &g.APIKey}).Err()
}

// Start registers a payment. The answer is only a number: the payment's, or an
// error's below zero.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := g.send(ctx, "gateway-send", pardakht.Form(map[string]string{
		"amount":      strconv.FormatInt(order.Amount.Rial(), 10),
		"redirect":    order.CallbackURL,
		"factorId":    pardakht.Number(order.ID),
		"name":        order.Customer.Name,
		"email":       order.Customer.Email,
		"description": order.Description,
	}, order.Extra))
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text()
	if res.Int() <= 0 {
		return pardakht.Payment{}, res.Fail(startCodes, token, "")
	}

	return pardakht.Payment{Token: token, RedirectURL: host + "gateway-" + token + "-get"}, nil
}

// Verify asks for the money, with the receipt that only the callback has.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("id_get") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another id_get")
		}
		receipt := callback.Get("trans_id")
		if receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, "", "the callback has no trans_id")
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	res, err := g.send(ctx, "gateway-result-second", url.Values{"id_get": {payment.Token}, "trans_id": {payment.Reference}, "json": {"1"}})
	if err != nil {
		return payment, err
	}
	// 11 is a payment that an earlier call verified.
	code := cmp.Or(res.Text("status"), res.Text())
	if code != "1" && code != "11" {
		return payment, res.Fail(codes, code, "")
	}
	if code == "1" || res.Text("amount") != "" {
		if err := payment.Took(pardakht.Rial(res.Int("amount"))); err != nil {
			return payment, err
		}
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Reference
	payment.Card = res.Text("cardNum")
	payment.AlreadyVerified = code == "11"

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, path string, form url.Values) (pardakht.Response, error) {
	form.Set("api", g.APIKey)

	return pardakht.Send(ctx, pardakht.Request{URL: host + path, Form: form})
}
