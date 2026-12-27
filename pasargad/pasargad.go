// Package pasargad takes payments through Pasargad Electronic Payment (PEP).
//
// Documentation: https://github.com/pep-ipg/Dorsa-IPG-pasargad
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
	// PayerChecks is what the contract has to check of an order's payer, from
	// PASARGAD_PAYER_CHECKS: national_code,mobile.
	PayerChecks []pardakht.PayerCheck
}

// New returns the terminal of the PASARGAD_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"1":     pardakht.NotPaid,
	"2":     pardakht.UnknownResult,
	"401":   pardakht.InvalidCredentials,
	"500":   pardakht.GatewayError,
	"13000": pardakht.InvalidRequest,
	"13001": pardakht.InvalidCredentials,
	"13002": pardakht.InvalidCredentials,
	"13003": pardakht.DuplicateOrder,
	"13004": pardakht.InvalidCredentials,
	"13005": pardakht.GatewayError,
	"13008": pardakht.InvalidCredentials,
	"13009": pardakht.PaymentNotFound,
	"13016": pardakht.PaymentNotFound,
	"13018": pardakht.PaymentNotFound,
	"13021": pardakht.Canceled,
	"13022": pardakht.NotPaid,
	"13025": pardakht.NotPaid,
	"13027": pardakht.PayerMismatch, // the mobile is not of the card's owner
	"13028": pardakht.InvalidCallbackURL,
	"13029": pardakht.InvalidState, // it was confirmed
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
	"13323": pardakht.PayerMismatch, // the national code is not of the card's owner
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
var done = map[string]bool{"13029": true, "13046": true}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "pasargad"), Title: "پاسارگاد", Kind: pardakht.Bank, PayerChecks: append([]pardakht.PayerCheck{pardakht.PayerCard}, g.PayerChecks...), HashesCards: true}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"USERNAME": &g.Username, "PASSWORD": &g.Password, "TERMINAL_NUMBER": &g.TerminalNumber}).
		Optional("URL", &g.URL, "https://pep.shaparak.ir/dorsa1").
		PayerChecks(&g.PayerChecks, pardakht.PayerNationalCode, pardakht.PayerMobile).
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
	for _, check := range g.Info().Enforces(order.Payer) {
		switch check {
		case pardakht.PayerNationalCode:
			body["nationalCode"] = order.Payer.NationalCode
		case pardakht.PayerMobile:
			body["mobileNumber"] = order.Payer.Mobile
		default:
			body["pans"] = order.Payer.Card() // Pasargad doesn't explain how to write more than one
		}
	}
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
	case status != "0" && status != "13031" && status != "13034":
		return payment, res.Fail(codes, status, "")
	}
	if paid.Int("amount") != payment.Amount.Rial() {
		return payment, pardakht.Fail(pardakht.AmountMismatch, "", "the payment is of "+paid.Text("amount"))
	}
	payment.TrackingCode = paid.Text("referenceNumber")
	payment.Card = paid.Text("cardNumber")
	payment.CardHash = paid.Text("hashedCardNumber")
	if !payment.AlreadyVerified {
		res, err := g.send(ctx, "confirm-transactions", named(payment))
		if done[res.Text("resultCode")] {
			payment.AlreadyVerified = true
		} else if err != nil {
			return payment, err
		}
		payment.Card = cmp.Or(res.Text("data", "maskedCardNumber"), payment.Card)
		payment.CardHash = cmp.Or(res.Text("data", "hashedCardNumber"), payment.CardHash)
	}
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "payment-inquiry", map[string]any{"invoiceId": pardakht.Number(payment.ID)})
	if err != nil {
		return payment, err
	}
	switch status := res.Text("data", "status"); status {
	case "13029", "13046":
		payment.Status = pardakht.StatusPaid
	case "13034":
		payment.Status = pardakht.StatusVerified
	case "0", "13022", "13031":
		payment.Status = pardakht.StatusPending
	case "13021", "13045":
		payment.Status = pardakht.StatusCanceled
	case "13025", "13030":
		payment.Status = pardakht.StatusFailed
	case "13033":
		payment.Status = pardakht.StatusReversed
	default:
		return payment, res.Fail(codes, status, "")
	}

	return payment, nil
}

// Reverse gives a paid payment back that [Gateway.Verify], which confirms, was
// not called for. Pasargad reverses only what its own softer verify had, so that
// goes first.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "verify-transactions", named(payment))
	if err == nil {
		res, err = g.send(ctx, "reverse-transactions", named(payment))
	}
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
