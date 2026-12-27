// Package sepordeh takes payments through Sepordeh.
//
// Documentation: https://sepordeh.com/webservice/
package sepordeh

import (
	"cmp"
	"context"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Sepordeh gateway. What is empty comes from the environment:
// SEPORDEH_MERCHANT_ID, and SEPORDEH_SANDBOX for tests.
type Gateway struct {
	Name       string
	MerchantID string
	Sandbox    bool
}

// New returns the gateway of the SEPORDEH_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"400": pardakht.InvalidRequest,
	"401": pardakht.InvalidCredentials,
	"403": pardakht.NotAllowed,
	"404": pardakht.PaymentNotFound,
	"500": pardakht.GatewayError,
	"503": pardakht.GatewayError,
}

// Info returns the name. Sepordeh counts in tomans.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "sepordeh"), Title: "سپرده", Kind: pardakht.Facilitator, Toman: true}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	settings := pardakht.ReadSettings(env, g.Info().Name)
	g.Sandbox = g.Sandbox || settings.Bool("SANDBOX")

	return settings.Require(map[string]*string{"MERCHANT_ID": &g.MerchantID}).Err()
}

func (g *Gateway) host() string {
	if g.Sandbox {
		return "https://sandbox.sepordeh.com/merchant/invoices/"
	}

	return "https://api.sepordeh.com/merchant/invoices/"
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := g.send(ctx, "add", pardakht.Form(map[string]string{
		"amount":      strconv.FormatInt(order.Amount.Toman(), 10),
		"callback":    order.CallbackURL,
		"orderId":     order.ID,
		"phone":       order.Customer.Mobile,
		"description": order.Description,
	}, order.Extra))
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("information", "invoice_id")
	if res.Text("status") != "200" || token == "" {
		return pardakht.Payment{}, fail(res)
	}

	return pardakht.Payment{Token: token, RedirectURL: g.host() + "pay/id:" + token}, nil
}

// Verify asks for the money, with the receipt that only the callback has. The
// answer has no amount, so its invoice must be the one of this payment.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("orderId") != payment.ID {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another orderId")
		}
		receipt := callback.Get("authority")
		if receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, "", "the callback has no authority")
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	res, err := g.send(ctx, "verify", url.Values{"authority": {payment.Reference}})
	if err != nil {
		return payment, err
	}
	// 101 is a payment that an earlier call verified.
	status := res.Text("status")
	if status != "200" && status != "101" {
		return payment, fail(res)
	}
	if invoice := res.Text("information", "invoice_id"); invoice != payment.Token {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the receipt is of another invoice")
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Token
	payment.Card = res.Text("information", "card")
	payment.AlreadyVerified = status == "101"

	return payment, nil
}

// PaymentStatus asks where a payment of the last 24 hours stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "get", url.Values{"id": {payment.Token}, "invoice_id": {payment.Token}})
	if err != nil {
		return payment, err
	}
	if res.Text("status") != "200" {
		return payment, fail(res)
	}
	switch status := res.Text("information", "status_id"); status {
	case "0", "2":
		payment.Status = pardakht.StatusPending
	case "1":
		payment.Status = pardakht.StatusPaid
	case "3":
		payment.Status = pardakht.StatusReversed
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, path string, form url.Values) (pardakht.Response, error) {
	form.Set("merchant", g.MerchantID)

	return pardakht.Send(ctx, pardakht.Request{URL: g.host() + path + "/", Form: form})
}

func fail(res pardakht.Response) error {
	return res.Fail(codes, res.Text("status"), res.Text("message"))
}
