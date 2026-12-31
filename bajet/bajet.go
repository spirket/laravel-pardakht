// Package bajet takes payments with the credit of Bajet, through JetPay.
//
// Bajet gives its documentation only to its shops, so this follows the package
// that works with it.
package bajet

import (
	"cmp"
	"context"
	"maps"
	"net/url"
	"time"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Bajet terminal. What is empty comes from the environment:
// BAJET_USERNAME, BAJET_PASSWORD, and BAJET_TERMINAL_ID, and BAJET_URL for a
// test server.
type Gateway struct {
	Name       string
	Username   string
	Password   string
	TerminalID string
	URL        string
}

// New returns the terminal of the BAJET_ variables.
func New() *Gateway { return &Gateway{} }

// statuses are the words for a payment. SUCCESS waits for Verify.
var statuses = map[string]pardakht.Status{
	"INIT":     pardakht.StatusPending,
	"PEND":     pardakht.StatusPending,
	"SUCCESS":  pardakht.StatusPending,
	"VERIFIED": pardakht.StatusPaid,
	"REVERSE":  pardakht.StatusReversed,
	"REFUND":   pardakht.StatusRefunded,
	"FAILED":   pardakht.StatusFailed,
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "bajet"), Title: "باجت", Kind: pardakht.PayLater}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"USERNAME": &g.Username, "PASSWORD": &g.Password, "TERMINAL_ID": &g.TerminalID}).
		Optional("URL", &g.URL, "https://jetpay.mybajet.ir").
		Err()
}

// Start registers a payment. Extra can have the customer's "nationalId", and
// the "basketItems" with the brand and product type that Bajet has numbers for.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"orderId": order.ID, "amount": order.Amount, "returnUrl": order.CallbackURL}
	if order.Mobile() != "" {
		body["mobile"] = order.Mobile()
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "order", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: res.Text("referenceId"), RedirectURL: res.Text("referUrl")}, nil
}

// Verify asks for the money, after Bajet tells that the customer paid it.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, _ url.Values) (pardakht.Payment, error) {
	res, err := g.inquire(ctx, payment)
	if err != nil {
		return payment, err
	}
	status := res.Text("finalStatus")
	if err := payment.Costs(pardakht.Rial(res.Int("amount")), status == "VERIFIED"); err != nil {
		return payment, err
	}
	switch status {
	case "VERIFIED":
		payment.AlreadyVerified = true
	case "SUCCESS":
		if res, err = g.send(ctx, "verify", reference(payment)); err != nil {
			return payment, err
		}
		if err := payment.Took(pardakht.Rial(res.Int("creditAmount") + res.Int("cashAmount"))); err != nil {
			return payment, err
		}
	case "INIT", "PEND":
		return payment, pardakht.Fail(pardakht.InProgress, status, "")
	case "FAILED", "REVERSE", "REFUND":
		return payment, pardakht.Fail(pardakht.NotPaid, status, "")
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Token

	return payment, nil
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.inquire(ctx, payment)
	if err != nil {
		return payment, err
	}
	status, known := statuses[res.Text("finalStatus")]
	if !known {
		return payment, pardakht.Fail(pardakht.UnknownError, res.Text("finalStatus"), "")
	}
	payment.Status = status

	return payment, nil
}

func (g *Gateway) inquire(ctx context.Context, payment pardakht.Payment) (pardakht.Body, error) {
	return g.send(ctx, "inquiry", reference(payment))
}

func reference(payment pardakht.Payment) map[string]any {
	return map[string]any{"referenceId": payment.Token}
}

func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Body, error) {
	res, err := pardakht.Access{Account: []string{g.URL, g.TerminalID, g.Username}, Fetch: g.login}.Send(ctx, pardakht.Request{URL: g.URL + "/api/v1/jetpay/" + path, JSON: body})
	if err != nil {
		return pardakht.Body{}, err
	}

	return result(res)
}

// result returns what is under "result".
func result(res pardakht.Response) (pardakht.Body, error) {
	if !res.OK() || !res.True("success") {
		return pardakht.Body{}, res.Fail(nil, res.Text("result", "error", "code"), res.Text("result", "error", "message"))
	}

	return res.At("result"), nil
}

// login gets a token. Bajet doesn't tell how long it lives, and a 401 brings a
// new one.
func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:  g.URL + "/api/v1/jetpay/token",
		JSON: map[string]string{"username": g.Username, "password": g.Password, "terminalId": g.TerminalID},
	})
	if err != nil {
		return "", 0, err
	}
	body, err := result(res)

	return body.Text("token"), 20 * time.Minute, err
}
