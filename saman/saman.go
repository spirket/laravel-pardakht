// Package saman takes payments through Saman Electronic Payment (SEP), and
// through BluPay for the terminals that have it.
//
// Documentation: version 3.6 of the internet gateway's guide, from https://sep.ir
package saman

import (
	"cmp"
	"context"
	"encoding/json"
	"maps"
	"net/url"
	"strings"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

const page = "https://sep.shaparak.ir/OnlinePG/OnlinePG"

// Gateway is one Saman terminal. What is empty comes from the environment:
// SAMAN_TERMINAL_ID.
type Gateway struct {
	Name       string
	TerminalID string
}

// New returns the terminal of the SAMAN_ variables.
func New() *Gateway { return &Gateway{} }

var startCodes = map[string]pardakht.Code{
	"5":  pardakht.InvalidRequest,
	"8":  pardakht.InvalidIP,
	"10": pardakht.PaymentNotFound,
	"11": pardakht.NotAllowed,
	"12": pardakht.InvalidMerchant,
	"21": pardakht.InvalidRequest,
}

var codes = map[string]pardakht.Code{
	"-2":   pardakht.PaymentNotFound,
	"-6":   pardakht.VerifyExpired,
	"-104": pardakht.MerchantInactive,
	"-105": pardakht.InvalidMerchant,
	"-106": pardakht.InvalidIP,
	"2":    pardakht.UnknownResult, // a repeat, whose answer has no payment
	"5":    pardakht.NotPaid,       // the money went back
}

// Info returns the name. The documentation has no limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "saman"), Title: "سامان", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"TERMINAL_ID": &g.TerminalID}).Err()
}

// Start registers a payment, which the customer has 20 minutes for.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"action": "token", "TerminalId": g.TerminalID, "Amount": order.Amount, "ResNum": order.ID, "RedirectUrl": order.CallbackURL}
	if mobile := strings.TrimPrefix(order.Mobile(), "0"); mobile != "" {
		body["CellNumber"] = mobile
	}
	maps.Copy(body, order.Extra)
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://sep.shaparak.ir/onlinepg/onlinepg", JSON: body})
	if err != nil {
		return pardakht.Payment{}, err
	}
	if res.Text("status") != "1" {
		return pardakht.Payment{}, res.Fail(startCodes, res.Text("errorCode"), res.Text("errorDesc"))
	}
	token := res.Text("token")

	return pardakht.Payment{
		Token: token,
		// The header is of the terminals that have BluPay.
		RedirectURL: cmp.Or(res.Header.Get("X-IPG-Url"), page),
		// GetMethod brings the customer back with a GET.
		RedirectFields: map[string]string{"Token": token, "GetMethod": "true"},
	}, nil
}

// Verify asks for the money, within 30 minutes of the payment. Saman knows the
// payment only by the receipt of the callback.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("ResNum") != payment.ID {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another ResNum")
		}
		if token := callback.Get("Token"); token != "" && token != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another Token")
		}
		state, status, receipt := callback.Get("State"), callback.Get("Status"), callback.Get("RefNum")
		if status == "1" {
			return payment, pardakht.Fail(pardakht.Canceled, status, state)
		}
		if state != "OK" || receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, status, state)
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}

	res, err := g.send(ctx, "VerifyTransaction", payment)
	if err != nil {
		return payment, err
	}
	code, amount := res.Text("ResultCode"), res.Int("TransactionDetail", "OrginalAmount")
	if code != "0" && (code != "2" || amount == 0) {
		return payment, res.Fail(codes, code, res.Text("ResultDescription"))
	}
	if err := payment.Took(pardakht.Rial(amount)); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("TransactionDetail", "RRN")
	payment.Card = res.Text("TransactionDetail", "MaskedPan")
	payment.CardHash = res.Text("TransactionDetail", "HashedPan")
	payment.AlreadyVerified = code == "2"

	return payment, nil
}

// Reverse gives the whole payment back, within 50 minutes of the payment.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "ReverseTransaction", payment)
	if err != nil {
		return payment, err
	}
	// A repeat is a reverse whose first answer was lost.
	if code := res.Text("ResultCode"); code != "0" && code != "2" {
		return payment, res.Fail(codes, code, res.Text("ResultDescription"))
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, method string, payment pardakht.Payment) (pardakht.Response, error) {
	return pardakht.Send(ctx, pardakht.Request{
		URL:  "https://sep.shaparak.ir/verifyTxnRandomSessionkey/ipg/" + method,
		JSON: map[string]any{"RefNum": payment.Reference, "TerminalNumber": json.Number(g.TerminalID)},
	})
}
