// Package zibal takes payments through Zibal.
//
// Documentation: https://help.zibal.ir/ipg, and https://help.zibal.ir/platform/
// for the refunds.
package zibal

import (
	"cmp"
	"context"
	"maps"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Zibal account. What is empty comes from the environment:
// ZIBAL_MERCHANT. The merchant "zibal" pays with no money. Refunds also need
// ZIBAL_ACCESS_TOKEN and ZIBAL_ACCOUNT_ID.
type Gateway struct {
	Name     string
	Merchant string
	// AccessToken is one of the panel's API tokens, and AccountID the company's
	// bank account that is connected to Zibal and that refunds leave.
	AccessToken string
	AccountID   string
}

// New returns the account of the ZIBAL_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"102": pardakht.InvalidMerchant,
	"103": pardakht.MerchantInactive,
	"104": pardakht.InvalidMerchant,
	"105": pardakht.AmountOutOfRange,
	"106": pardakht.InvalidCallbackURL,
	"107": pardakht.InvalidRequest,
	"108": pardakht.InvalidRequest,
	"109": pardakht.InvalidRequest,
	"110": pardakht.InvalidRequest,
	"111": pardakht.InvalidRequest,
	"112": pardakht.NotAllowed,
	"113": pardakht.AmountOutOfRange,
	"114": pardakht.InvalidRequest,
	"115": pardakht.InvalidIP,
	"116": pardakht.InvalidRequest,
	"117": pardakht.InvalidRequest,
	"118": pardakht.InvalidRequest,
	"140": pardakht.InvalidRequest,
	"141": pardakht.InvalidRequest,
	"202": pardakht.NotPaid,
	"203": pardakht.PaymentNotFound,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "zibal"), Title: "زیبال", Kind: pardakht.Facilitator, Min: pardakht.Rial(1_000), Max: pardakht.Rial(4_000_000_000), PayerChecks: []pardakht.PayerCheck{pardakht.PayerNationalCode, pardakht.PayerMobile, pardakht.PayerCards}}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"MERCHANT": &g.Merchant}).
		Optional("ACCESS_TOKEN", &g.AccessToken, "").
		Optional("ACCOUNT_ID", &g.AccountID, "").
		Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"amount": order.Amount, "callbackUrl": order.CallbackURL, "orderId": order.ID}
	if order.Description != "" {
		body["description"] = order.Description
	}
	if order.Mobile() != "" {
		body["mobile"] = order.Mobile()
	}
	maps.Copy(body, order.Extra)
	if order.Payer.NationalCode != "" {
		body["nationalCode"] = order.Payer.NationalCode
	}
	if order.Payer.Mobile != "" {
		body["mobile"], body["checkMobileWithCard"] = order.Payer.Mobile, true
	}
	if len(order.Payer.Cards) > 0 {
		body["allowedCards"] = order.Payer.Cards
	}
	res, err := g.send(ctx, "request", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	id := res.Text("trackId")

	return pardakht.Payment{Token: id, RedirectURL: "https://gateway.zibal.ir/start/" + id}, nil
}

// Verify asks for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback == nil {
		// Verify calls a payment not paid whose customer is still at the bank,
		// so without a callback the status comes first.
		res, err := g.inquire(ctx, payment)
		if err != nil {
			return payment, err
		}
		if err := failure(res.Text("status")); err != nil {
			return payment, err
		}
	} else if callback.Get("trackId") != payment.Token {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another trackId")
	} else if callback.Get("success") != "1" {
		return payment, cmp.Or(failure(callback.Get("status")), pardakht.Fail(pardakht.NotPaid, callback.Get("status"), ""))
	}

	res, err := g.send(ctx, "verify", trackID(payment))
	if err != nil {
		return payment, err
	}
	if payment.AlreadyVerified = res.Text("result") == "201"; payment.AlreadyVerified {
		// The answer to a second verify has no details.
		if res, err = g.inquire(ctx, payment); err != nil {
			return payment, err
		}
		if status := res.Text("status"); status != "1" {
			return payment, pardakht.Fail(pardakht.InvalidState, status, "")
		}
	}
	if err := payment.Took(pardakht.Rial(res.Int("amount"))); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = cmp.Or(res.Text("refNumber"), payment.Token)
	payment.Card = res.Text("cardNumber")

	return payment, nil
}

// failure returns why a payment of this status can't be verified, or nil when
// it can.
func failure(status string) *pardakht.Error {
	switch status {
	case "1", "2":
		return nil
	case "-1":
		return pardakht.Fail(pardakht.InProgress, status, "")
	case "-2", "11":
		return pardakht.Fail(pardakht.GatewayError, status, "")
	case "3":
		return pardakht.Fail(pardakht.Canceled, status, "")
	case "15", "16", "18":
		return pardakht.Fail(pardakht.InvalidState, status, "")
	}
	if code, err := strconv.Atoi(status); err == nil && code >= 4 && code <= 21 {
		return pardakht.Fail(pardakht.NotPaid, status, "")
	}

	return pardakht.Fail(pardakht.UnknownError, status, "")
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.inquire(ctx, payment)
	if err != nil {
		return payment, err
	}
	switch status := res.Text("status"); status {
	case "1":
		payment.Status = pardakht.StatusPaid
	case "2", "-1":
		payment.Status = pardakht.StatusPending
	case "15":
		payment.Status = pardakht.StatusRefunded
	case "16":
		payment.Status = pardakht.StatusRefundPending
	case "18":
		payment.Status = pardakht.StatusReversed
	default:
		e := failure(status)
		switch e.Code {
		case pardakht.Canceled:
			payment.Status = pardakht.StatusCanceled
		case pardakht.NotPaid:
			payment.Status = pardakht.StatusFailed
		default:
			return payment, e
		}
	}

	return payment, nil
}

func (g *Gateway) inquire(ctx context.Context, payment pardakht.Payment) (pardakht.Response, error) {
	return g.send(ctx, "inquiry", trackID(payment))
}

func trackID(payment pardakht.Payment) map[string]any {
	id, _ := strconv.ParseInt(payment.Token, 10, 64)

	return map[string]any{"trackId": id}
}

func (g *Gateway) send(ctx context.Context, method string, body map[string]any) (pardakht.Response, error) {
	body["merchant"] = g.Merchant
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://gateway.zibal.ir/v1/" + method, JSON: body})
	if err != nil {
		return res, err
	}
	if result := res.Text("result"); result != "100" && (method != "verify" || result != "201") {
		return res, res.Fail(codes, result, res.Text("message"))
	}

	return res, nil
}
