// Package paystar takes payments through PayStar.
//
// Documentation: https://docs.paystar.ir/docs/gateway
package paystar

import (
	"cmp"
	"context"
	"crypto/hmac"
	"crypto/sha512"
	"encoding/hex"
	"maps"
	"net/url"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one PayStar account. What is empty comes from the environment:
// PAYSTAR_GATEWAY_ID and PAYSTAR_SIGN_KEY.
type Gateway struct {
	Name      string
	GatewayID string
	SignKey   string
}

// New returns the account of the PAYSTAR_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1":              pardakht.InvalidRequest,
	"-2":              pardakht.MerchantInactive,
	"-3":              pardakht.DuplicateOrder,
	"-4":              pardakht.AmountOutOfRange,
	"-5":              pardakht.PaymentNotFound,
	"-6":              pardakht.InvalidState,
	"-7":              pardakht.InvalidRequest,
	"-8":              pardakht.InvalidState,
	"-9":              pardakht.NotPaid,
	"-16":             pardakht.NotAllowed,
	"-98":             pardakht.NotPaid,
	"-99":             pardakht.GatewayError,
	"unauthenticated": pardakht.InvalidCredentials,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "paystar"), Title: "پی‌استار", Kind: pardakht.Facilitator, Min: pardakht.Rial(100_000), Max: pardakht.Rial(500_000_000)}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"GATEWAY_ID": &g.GatewayID, "SIGN_KEY": &g.SignKey}).Err()
}

func (g *Gateway) sign(amount pardakht.Money, parts ...string) string {
	hash := hmac.New(sha512.New, []byte(g.SignKey))
	text, _ := amount.MarshalText()
	hash.Write([]byte(string(text) + "#" + strings.Join(parts, "#")))

	return hex.EncodeToString(hash.Sum(nil))
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{
		"amount":          order.Amount,
		"order_id":        order.ID,
		"callback":        order.CallbackURL,
		"callback_method": 1, // GET
		"sign":            g.sign(order.Amount, order.ID, order.CallbackURL),
	}
	customer := order.Customer
	for name, value := range map[string]string{"name": customer.Name, "phone": customer.Mobile, "mail": customer.Email, "description": order.Description} {
		if value != "" {
			body[name] = value
		}
	}
	maps.Copy(body, order.Extra)
	data, err := g.send(ctx, "create", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{
		Token:       data.Text("ref_num"),
		RedirectURL: "https://core.paystar.ir/api/pardakht/payment?token=" + url.QueryEscape(data.Text("token")),
	}, nil
}

// Verify asks for the money, within 10 minutes of the payment. It signs the
// card and the tracking code, which only the callback has, and keeps them in
// the payment's Meta for the next time.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("ref_num") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another ref_num")
		}
		if status := callback.Get("status"); status != "1" {
			return payment, pardakht.Fail(cmp.Or(codes[status], pardakht.NotPaid), status, "")
		}
		payment.Meta = map[string]string{"card_number": callback.Get("card_number"), "tracking_code": callback.Get("tracking_code")}
	} else if done, err := g.verified(ctx, payment); err != nil || done.Paid() {
		return done, err
	}

	card, tracking := payment.Meta["card_number"], payment.Meta["tracking_code"]
	_, err := g.send(ctx, "verify", map[string]any{
		"ref_num": payment.Token,
		"amount":  payment.Amount,
		"sign":    g.sign(payment.Amount, payment.Token, card, tracking),
	})
	if e, ok := err.(*pardakht.Error); ok && e.BankCode == "-6" {
		// An earlier verify arrived.
		return g.verified(ctx, payment)
	}
	if err != nil {
		return payment, err
	}
	payment.Status, payment.TrackingCode, payment.Card = pardakht.StatusPaid, tracking, card

	return payment, nil
}

// verified returns the payment as an earlier verify left it, still pending
// when it can be verified now.
func (g *Gateway) verified(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	data, err := g.send(ctx, "inquiry", map[string]any{"ref_num": payment.Token})
	if err != nil {
		return payment, err
	}
	switch status := data.Text("status"); status {
	case "SUCCEED":
		if err := payment.Took(pardakht.Rial(data.Int("payment_amount"))); err != nil {
			return payment, err
		}
		payment.Status, payment.AlreadyVerified = pardakht.StatusPaid, true
		payment.TrackingCode, payment.Card = data.Text("tracking_code"), data.Text("card_number")

		return payment, nil
	case "INIT":
		return payment, pardakht.Fail(pardakht.InProgress, status, "")
	case "VERIFY_PENDING":
		if payment.Meta["tracking_code"] == "" {
			return payment, pardakht.Fail(pardakht.InProgress, status, "PayStar can't verify a payment without its callback")
		}

		return payment, nil
	case "CANCELED":
		return payment, pardakht.Fail(pardakht.Canceled, status, "")
	case "UNVERIFIED":
		return payment, pardakht.Fail(pardakht.VerifyExpired, status, "")
	case "FAILED":
		return payment, pardakht.Fail(pardakht.NotPaid, status, "")
	case "REVERSED":
		return payment, pardakht.Fail(pardakht.InvalidState, status, "")
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	data, err := g.send(ctx, "inquiry", map[string]any{"ref_num": payment.Token})
	if err != nil {
		return payment, err
	}
	switch status := data.Text("status"); status {
	case "SUCCEED":
		payment.Status = pardakht.StatusPaid
	case "INIT", "VERIFY_PENDING":
		payment.Status = pardakht.StatusPending
	case "FAILED", "UNVERIFIED":
		payment.Status = pardakht.StatusFailed
	case "CANCELED":
		payment.Status = pardakht.StatusCanceled
	case "REVERSED":
		payment.Status = pardakht.StatusReversed
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}

	return payment, nil
}

// send returns what is under "data".
func (g *Gateway) send(ctx context.Context, method string, body map[string]any) (pardakht.Body, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:    "https://core.paystar.ir/api/pardakht/" + method,
		Client: httpclient.AcceptJSON().Token(g.GatewayID),
		JSON:   body,
	})
	if err != nil {
		return pardakht.Body{}, err
	}
	if status := res.Text("status"); status != "1" {
		return pardakht.Body{}, res.Fail(codes, status, res.Text("message"))
	}

	return res.At("data"), nil
}
