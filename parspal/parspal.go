// Package parspal takes payments through ParsPal.
//
// Documentation: https://developer.parspal.com
package parspal

import (
	"cmp"
	"context"
	"maps"
	"net/url"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one ParsPal gateway. What is empty comes from the environment:
// PARSPAL_API_KEY, and PARSPAL_SANDBOX for tests.
type Gateway struct {
	Name    string
	APIKey  string
	Sandbox bool
}

// New returns the gateway of the PARSPAL_ variables.
func New() *Gateway { return &Gateway{} }

// codes are the numbers of a failed request and the words of a failed verify.
var codes = map[string]pardakht.Code{
	"-2":                     pardakht.InvalidCredentials,
	"-1":                     pardakht.InvalidCredentials,
	"1":                      pardakht.AmountOutOfRange,
	"2":                      pardakht.InvalidCallbackURL,
	"3":                      pardakht.InvalidRequest,
	"4":                      pardakht.InvalidIP,
	"10":                     pardakht.MerchantInactive,
	"11":                     pardakht.MerchantInactive,
	"12":                     pardakht.MerchantInactive,
	"20":                     pardakht.GatewayError,
	"30":                     pardakht.InvalidRequest,
	"UNAUTHORIZED":           pardakht.InvalidCredentials,
	"INVALID_APIKEY":         pardakht.InvalidCredentials,
	"INVALID_IP":             pardakht.InvalidIP,
	"INACTIVE_GATEWAY":       pardakht.MerchantInactive,
	"BLOCKED_GATEWAY":        pardakht.MerchantInactive,
	"NOTREADY_GATEWAY":       pardakht.MerchantInactive,
	"SERVICE_NOT_AVAILABLE":  pardakht.GatewayError,
	"BAD_REQUEST":            pardakht.InvalidRequest,
	"INVALID_DATA":           pardakht.InvalidRequest,
	"INVALID_RECEIPT_NUMBER": pardakht.PaymentNotFound,
	"AMOUNT_NOT_MATCH":       pardakht.AmountMismatch,
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "parspal"), Title: "پارس‌پال", Kind: pardakht.Facilitator}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	settings := pardakht.ReadSettings(env, g.Info().Name)
	g.Sandbox = g.Sandbox || settings.Bool("SANDBOX")

	return settings.Require(map[string]*string{"API_KEY": &g.APIKey}).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{
		"amount":      order.Amount,
		"return_url":  order.CallbackURL,
		"order_id":    order.ID,
		"description": order.Description,
		"payer":       map[string]string{"name": order.Customer.Name, "mobile": order.Customer.Mobile, "email": order.Customer.Email},
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "request", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	if res.Text("status") != "ACCEPTED" {
		return pardakht.Payment{}, fail(res)
	}

	return pardakht.Payment{Token: res.Text("payment_id"), RedirectURL: res.Text("link")}, nil
}

// Verify asks for the money, with the receipt that only the callback has.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("order_id") != payment.ID {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another order_id")
		}
		switch status := callback.Get("status"); status {
		case "100":
		case "99", "77":
			return payment, pardakht.Fail(pardakht.Canceled, status, "")
		default:
			return payment, pardakht.Fail(pardakht.NotPaid, status, "")
		}
		receipt := callback.Get("receipt_number")
		if receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, "", "the callback has no receipt_number")
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	res, err := g.send(ctx, "verify", map[string]any{"amount": payment.Amount, "receipt_number": payment.Reference})
	if err != nil {
		return payment, err
	}
	status := res.Text("status")
	if status != "SUCCESSFUL" && status != "VERIFIED" {
		return payment, fail(res)
	}
	if status == "SUCCESSFUL" || res.Text("paid_amount") != "" {
		if err := payment.Took(pardakht.Rial(res.Int("paid_amount"))); err != nil {
			return payment, err
		}
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Reference
	payment.AlreadyVerified = status == "VERIFIED"

	return payment, nil
}

// PaymentStatus asks where a payment stands. One that is not verified is
// pending, whether the customer paid or not.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "inquiry", map[string]any{"payment_id": payment.Token, "amount": payment.Amount})
	if err != nil {
		return payment, err
	}
	if res.Text("status") != "ACCEPTED" {
		return payment, fail(res)
	}
	payment.Status = pardakht.StatusPending
	if res.True("is_verified") {
		payment.Status = pardakht.StatusPaid
	}

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Response, error) {
	host := "https://api.parspal.com"
	if g.Sandbox {
		host = "https://sandbox.api.parspal.com"
	}

	return pardakht.Send(ctx, pardakht.Request{URL: host + "/v1/payment/" + path, Client: httpclient.AcceptJSON().Header("ApiKey", g.APIKey), JSON: body})
}

func fail(res pardakht.Response) error {
	return res.Fail(codes, cmp.Or(res.Text("error_code"), res.Text("status")), res.Text("message"))
}
