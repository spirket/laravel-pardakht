// Package pasargad takes payments through Pasargad Electronic Payment (PEP).
//
// This follows the packages that work with it.
package pasargad

import (
	"cmp"
	"context"
	"maps"
	"net/url"
	"strings"
	"time"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Pasargad terminal. What is empty comes from the environment:
// PASARGAD_USERNAME, PASARGAD_PASSWORD, and PASARGAD_TERMINAL_NUMBER, and
// PASARGAD_URL for another address.
type Gateway struct {
	Name           string
	Username       string
	Password       string
	TerminalNumber string
	URL            string
}

// New returns the terminal of the PASARGAD_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"1":     pardakht.NotPaid,
	"2":     pardakht.UnknownResult,
	"401":   pardakht.InvalidCredentials,
	"500":   pardakht.GatewayError,
	"13000": pardakht.InvalidRequest,
	"13002": pardakht.InvalidCredentials,
	"13003": pardakht.DuplicateOrder,
	"13005": pardakht.GatewayError,
	"13009": pardakht.PaymentNotFound,
	"13016": pardakht.PaymentNotFound,
	"13018": pardakht.PaymentNotFound,
	"13021": pardakht.Canceled,
	"13022": pardakht.NotPaid,
	"13025": pardakht.NotPaid,
	"13028": pardakht.InvalidCallbackURL,
	"13030": pardakht.NotPaid,
	"13033": pardakht.NotPaid, // it was reversed
	"13035": pardakht.InvalidState,
	"13045": pardakht.Canceled,
	"13047": pardakht.InvalidMerchant,
	"13049": pardakht.InProgress,
	"13055": pardakht.AmountOutOfRange,
	"13062": pardakht.DuplicateOrder,
	"13068": pardakht.AmountOutOfRange,
	"13075": pardakht.VerifyExpired,
	"13076": pardakht.InvalidState,
	"13082": pardakht.NotPaid,
	"13084": pardakht.GatewayError,
	"13085": pardakht.GatewayError,
	"13091": pardakht.GatewayError,
	"13094": pardakht.DuplicateOrder,
	"13096": pardakht.GatewayError,
	"13099": pardakht.InvalidMerchant,
	"13300": pardakht.MerchantInactive,
	"13301": pardakht.InvalidMerchant,
	"13303": pardakht.InvalidCredentials,
	"13319": pardakht.GatewayError,
	"13329": pardakht.GatewayError,
	"13343": pardakht.InvalidMerchant,
	"13350": pardakht.InvalidRequest,
	"13351": pardakht.InvalidRequest,
	"13352": pardakht.InvalidCredentials,
	"13354": pardakht.NotAllowed,
	"13371": pardakht.NotAllowed,
	"13399": pardakht.InvalidMerchant,
	"13407": pardakht.InvalidCredentials,
}

// done are the codes of a payment that an earlier call confirmed.
var done = map[string]bool{"13029": true, "13046": true, "13383": true}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "pasargad"), Title: "پاسارگاد", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"USERNAME": &g.Username, "PASSWORD": &g.Password, "TERMINAL_NUMBER": &g.TerminalNumber}).
		Optional("URL", &g.URL, "https://pep.shaparak.ir/dorsa1").
		Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{
		"invoice":        pardakht.Number(order.ID),
		"invoiceDate":    time.Now().In(pardakht.Tehran).Format("2006/01/02 15:04:05"),
		"amount":         order.Amount,
		"serviceCode":    8,
		"serviceType":    "PURCHASE",
		"terminalNumber": g.TerminalNumber,
		"callbackApi":    order.CallbackURL,
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "purchase", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: res.Text("data", "urlId"), RedirectURL: res.Text("data", "url")}, nil
}

// Verify asks what the customer paid, and then for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("invoiceId") != pardakht.Number(payment.ID) {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another invoiceId")
		}
		switch status := callback.Get("status"); strings.ToLower(status) {
		case "cancel":
			return payment, pardakht.Fail(pardakht.Canceled, status, "")
		case "failed", "expire":
			return payment, pardakht.Fail(pardakht.NotPaid, status, "")
		}
	}
	res, err := g.send(ctx, "payment-inquiry", map[string]any{"invoiceId": pardakht.Number(payment.ID)})
	if err != nil {
		return payment, err
	}
	paid := res.At("data")
	status := paid.Text("status")
	switch {
	case done[status]:
		payment.AlreadyVerified = true
	case status == "13022" && callback == nil:
		return payment, pardakht.Fail(pardakht.InProgress, status, "")
	case status != "0" && status != "13031":
		return payment, res.Fail(codes, status, "")
	}
	if paid.Int("amount") != payment.Amount.Rial() {
		return payment, pardakht.Fail(pardakht.AmountMismatch, "", "the payment is of "+paid.Text("amount"))
	}
	payment.TrackingCode = paid.Text("referenceNumber")
	payment.Card = paid.Text("cardNumber")
	if !payment.AlreadyVerified {
		res, err := g.send(ctx, "confirm-transactions", named(payment))
		if done[res.Text("resultCode")] {
			payment.AlreadyVerified = true
		} else if err != nil {
			return payment, err
		}
		payment.Card = cmp.Or(res.Text("data", "maskedCardNumber"), payment.Card)
	}
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// Reverse gives the whole payment back.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "reverse-transactions", named(payment))
	// 13033 is a reverse whose first answer was lost.
	if err != nil && res.Text("resultCode") != "13033" {
		return payment, err
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

func named(payment pardakht.Payment) map[string]any {
	return map[string]any{"invoice": pardakht.Number(payment.ID), "urlId": payment.Token}
}

func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Response, error) {
	res, err := pardakht.Access{Account: []string{g.URL, g.Username}, Fetch: g.login}.Send(ctx, pardakht.Request{URL: g.URL + "/api/payment/" + path, JSON: body})
	if err != nil {
		return res, err
	}
	if code := res.Text("resultCode"); code != "0" {
		return res, res.Fail(codes, code, res.Text("resultMsg"))
	}

	return res, nil
}

// login gets a token. Pasargad doesn't tell how long it lives, and a 401 brings
// a new one.
func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{URL: g.URL + "/token/getToken", JSON: map[string]string{"username": g.Username, "password": g.Password}})
	if err != nil {
		return "", 0, err
	}
	token := res.Text("token")
	if token == "" {
		return "", 0, res.Fail(codes, res.Text("resultCode"), res.Text("resultMsg"))
	}

	return token, 5 * time.Minute, nil
}
