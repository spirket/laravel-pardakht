// Package irandargah takes payments through IranDargah, with the second version
// of its API.
//
// Documentation: https://docs.irandargah.com
package irandargah

import (
	"cmp"
	"context"
	"crypto/rand"
	"maps"
	"net/http"
	"net/url"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one IranDargah gateway. What is empty comes from the environment:
// IRANDARGAH_TOKEN, and IRANDARGAH_SANDBOX for tests.
type Gateway struct {
	Name    string
	Token   string
	Sandbox bool
}

// New returns the gateway of the IRANDARGAH_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1":   pardakht.Canceled,
	"-2":   pardakht.InvalidRequest,
	"-3":   pardakht.InvalidCallbackURL,
	"-6":   pardakht.PaymentNotFound,
	"-8":   pardakht.InvalidRequest,
	"-9":   pardakht.InvalidRequest,
	"-10":  pardakht.AmountOutOfRange,
	"-11":  pardakht.NotPaid, // another amount, which goes back
	"-12":  pardakht.NotPaid, // another card
	"-13":  pardakht.DuplicateOrder,
	"-14":  pardakht.InvalidState,
	"-19":  pardakht.PaymentNotFound,
	"-21":  pardakht.NotPaid,
	"-22":  pardakht.InProgress,
	"-23":  pardakht.GatewayError,
	"-30":  pardakht.NotPaid, // the money went back
	"-31":  pardakht.UnknownResult,
	"-32":  pardakht.NotPaid,
	"-33":  pardakht.InvalidState,
	"-50":  pardakht.InvalidCredentials,
	"-51":  pardakht.InvalidCredentials,
	"-52":  pardakht.InvalidIP,
	"-53":  pardakht.MerchantInactive,
	"-54":  pardakht.TooManyRequests,
	"-55":  pardakht.InvalidCallbackURL,
	"-56":  pardakht.AmountOutOfRange,
	"-57":  pardakht.InvalidRequest,
	"-58":  pardakht.InvalidRequest,
	"-59":  pardakht.InvalidCallbackURL,
	"-60":  pardakht.InvalidRequest,
	"-61":  pardakht.InvalidMerchant,
	"-99":  pardakht.NotAllowed,
	"-102": pardakht.NotAllowed,
	"403":  pardakht.InvalidMerchant,
	"404":  pardakht.PaymentNotFound,
	"405":  pardakht.GatewayError,
	"451":  pardakht.MerchantInactive,
	"452":  pardakht.MerchantInactive,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "irandargah"), Title: "ایران درگاه", Kind: pardakht.Facilitator, Min: pardakht.Rial(100_000), Max: pardakht.Rial(4_000_000_000)}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	settings := pardakht.ReadSettings(env, g.Info().Name)
	g.Sandbox = g.Sandbox || settings.Bool("SANDBOX")

	return settings.Require(map[string]*string{"TOKEN": &g.Token}).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{
		"amount":       order.Amount,
		"order_id":     order.ID,
		"callback_url": order.CallbackURL,
		"action":       http.MethodGet, // how the customer comes back
	}
	for name, value := range map[string]string{"mobile": order.Customer.Mobile, "description": order.Description} {
		if value != "" {
			body[name] = value
		}
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "payments", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	transaction := res.At("data", "transaction")

	return pardakht.Payment{Token: transaction.Text("authority"), RedirectURL: transaction.Text("gateway_url")}, nil
}

// Verify asks for the money. A second one gets the same answer as the first.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("authority") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another authority")
		}
		switch code := callback.Get("status_code"); code {
		case "201", "100":
		case "-1":
			return payment, pardakht.Fail(pardakht.Canceled, code, callback.Get("message"))
		default:
			return payment, pardakht.Fail(pardakht.NotPaid, code, callback.Get("message"))
		}
		payment.Card = callback.Get("card_pan")
	}
	res, err := g.send(ctx, "verifications", map[string]any{"authority": payment.Token, "amount": payment.Amount, "order_id": payment.ID})
	if err != nil {
		return payment, err
	}
	verification := res.At("data", "verification")
	if err := payment.Took(pardakht.Rial(verification.Int("amount"))); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = verification.Text("ref_id")

	return payment, nil
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "payments/"+url.PathEscape(payment.Token), nil)
	if err != nil {
		return payment, err
	}
	switch status := res.Text("data", "transaction", "status"); status {
	case "completed":
		payment.Status = pardakht.StatusPaid
	case "pending":
		payment.Status = pardakht.StatusPending
	case "cancelled":
		payment.Status = pardakht.StatusCanceled
	case "failed", "timeout":
		payment.Status = pardakht.StatusFailed
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}

	return payment, nil
}

// send posts the body, or only asks when there is none.
func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Response, error) {
	host := "https://ipg.irandargah.com"
	if g.Sandbox {
		host = "https://sandbox.irandargah.com"
	}
	client := httpclient.AcceptJSON().Token(g.Token)
	request := pardakht.Request{Method: http.MethodGet, URL: host + "/v2/" + path, Client: client}
	if body != nil {
		request.Method, request.JSON = http.MethodPost, body
		request.Client = client.Header("Idempotency-Key", rand.Text())
	}
	res, err := pardakht.Send(ctx, request)
	if err != nil {
		return res, err
	}
	// A payment that is not finished has no success, and no error.
	if !res.True("success") && res.Text("data", "transaction", "status") == "" {
		code := cmp.Or(res.Text("error", "code"), res.Text("code"), res.Text("status_code"))

		return res, res.Fail(codes, code, cmp.Or(res.Text("error", "message"), res.Text("message")))
	}

	return res, nil
}
