// Package sepehr takes payments through Sepehr, the gateway of Bank Saderat.
//
// This follows the packages that work with it, which agree on its service.
package sepehr

import (
	"cmp"
	"context"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Sepehr terminal. What is empty comes from the environment:
// SEPEHR_TERMINAL_ID.
type Gateway struct {
	Name       string
	TerminalID string
}

// New returns the terminal of the SEPEHR_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1": pardakht.PaymentNotFound,
	"-2": pardakht.InvalidIP,
	"-3": pardakht.GatewayError,
	"-4": pardakht.InvalidState,
	"-5": pardakht.InvalidIP,
	"-6": pardakht.NotAllowed,
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "sepehr"), Title: "سپهر صادرات", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"TERMINAL_ID": &g.TerminalID}).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := g.send(ctx, "GetToken", pardakht.Form(map[string]string{
		"TerminalID":  g.TerminalID,
		"InvoiceID":   pardakht.Number(order.ID),
		"Amount":      strconv.FormatInt(order.Amount.Rial(), 10),
		"callbackURL": order.CallbackURL,
		"CellNumber":  order.Customer.Mobile,
		"Payload":     order.Description,
	}, order.Extra))
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("Accesstoken")
	if res.Text("Status") != "0" || token == "" {
		return pardakht.Payment{}, res.Fail(codes, res.Text("Status"), res.Text("Message"))
	}

	return pardakht.Payment{
		Token:       token,
		RedirectURL: "https://sepehr.shaparak.ir:8080/Pay",
		// getMethod brings the customer back with a GET.
		RedirectFields: map[string]string{"token": token, "terminalID": g.TerminalID, "getMethod": "1"},
	}, nil
}

// Verify asks for the money. Sepehr knows the payment only by the receipt of
// the callback.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("invoiceid") != pardakht.Number(payment.ID) {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another invoiceid")
		}
		code, receipt := callback.Get("respcode"), callback.Get("digitalreceipt")
		if code == "-1" {
			return payment, pardakht.Fail(pardakht.Canceled, code, callback.Get("respmsg"))
		}
		if code != "0" || receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, code, callback.Get("respmsg"))
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
		payment.TrackingCode = callback.Get("rrn")
		payment.Card = callback.Get("cardnumber")
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	res, err := g.send(ctx, "Advice", url.Values{"digitalreceipt": {payment.Reference}, "Tid": {g.TerminalID}})
	if err != nil {
		return payment, err
	}
	// ReturnId is the amount, or the code of an error.
	status, result := res.Text("Status"), res.Int("ReturnId")
	if (status != "Ok" && status != "Duplicate") || result <= 0 {
		return payment, res.Fail(codes, res.Text("ReturnId"), res.Text("Message"))
	}
	if err := payment.Took(pardakht.Rial(result)); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.AlreadyVerified = status == "Duplicate"

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, path string, form url.Values) (pardakht.Response, error) {
	return pardakht.Send(ctx, pardakht.Request{URL: "https://sepehr.shaparak.ir:8081/V1/PeymentApi/" + path, Form: form})
}
