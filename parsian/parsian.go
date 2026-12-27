// Package parsian takes payments through Parsian Electronic Commerce (PEC).
//
// This follows the packages that work with it, which agree on its SOAP service.
package parsian

import (
	"cmp"
	"context"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Parsian account. What is empty comes from the environment:
// PARSIAN_PIN, which Parsian also calls LoginAccount.
type Gateway struct {
	Name string
	PIN  string
}

// New returns the account of the PARSIAN_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1552": pardakht.NotAllowed,
	"-1550": pardakht.InvalidState,
	"-1549": pardakht.InvalidState,
	"-1531": pardakht.NotPaid,
	"-1530": pardakht.NotAllowed,
	"-1528": pardakht.PaymentNotFound,
	"-1000": pardakht.GatewayError,
	"-138":  pardakht.Canceled,
	"-132":  pardakht.AmountOutOfRange,
	"-131":  pardakht.PaymentNotFound,
	"-130":  pardakht.VerifyExpired,
	"-128":  pardakht.InvalidIP,
	"-127":  pardakht.InvalidCallbackURL,
	"-126":  pardakht.InvalidMerchant,
	"-121":  pardakht.InvalidRequest,
	"-120":  pardakht.InvalidRequest,
	"-118":  pardakht.InvalidRequest,
	"-117":  pardakht.InvalidRequest,
	"-116":  pardakht.InvalidRequest,
	"-113":  pardakht.InvalidRequest,
	"-112":  pardakht.DuplicateOrder,
	"-111":  pardakht.AmountOutOfRange,
	"-108":  pardakht.NotAllowed,
	"-107":  pardakht.NotAllowed,
	"-103":  pardakht.NotAllowed,
	"-102":  pardakht.NotPaid, // it was reversed
	"-101":  pardakht.InvalidMerchantOrIP,
	"-100":  pardakht.MerchantInactive,
	"-1":    pardakht.GatewayError,
	"3":     pardakht.InvalidMerchant,
	"58":    pardakht.NotAllowed,
	"61":    pardakht.AmountOutOfRange,
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "parsian"), Title: "پارسیان", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"PIN": &g.PIN}).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := g.call(ctx, "Sale", "SalePaymentRequest",
		[2]string{"Amount", strconv.FormatInt(order.Amount.Rial(), 10)},
		[2]string{"OrderId", pardakht.Number(order.ID)},
		[2]string{"CallBackUrl", order.CallbackURL},
		[2]string{"AdditionalData", order.Description},
		[2]string{"Originator", order.Customer.Mobile},
	)
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("Token")
	if res.Text("Status") != "0" || token == "" || token == "0" {
		return pardakht.Payment{}, fail(res)
	}

	return pardakht.Payment{Token: token, RedirectURL: "https://pec.shaparak.ir/NewIPG/?Token=" + url.QueryEscape(token)}, nil
}

// Verify asks for the money. Parsian's answer has no amount: it is the one that
// the token was made for.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("Token") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another Token")
		}
		switch status := callback.Get("status"); status {
		case "0":
		case "-138":
			return payment, pardakht.Fail(pardakht.Canceled, status, "")
		default:
			return payment, pardakht.Fail(pardakht.NotPaid, status, "")
		}
	}
	res, err := g.call(ctx, "Confirm", "ConfirmPayment", [2]string{"Token", payment.Token})
	if err != nil {
		return payment, err
	}
	switch status := res.Text("Status"); {
	case status == "0" && res.Int("RRN") > 0:
	case status == "-1533", status == "2":
		payment.AlreadyVerified = true
	case status == "-1531" && callback == nil:
		return payment, pardakht.Fail(pardakht.InProgress, status, res.Text("Message"))
	default:
		return payment, fail(res)
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = cmp.Or(res.Text("RRN"), callback.Get("RRN"))
	payment.Card = res.Text("CardNumberMasked")

	return payment, nil
}

// Reverse gives the whole payment back.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.call(ctx, "Reversal", "ReversalRequest", [2]string{"Token", payment.Token})
	if err != nil {
		return payment, err
	}
	// -1551 is a reverse whose first answer was lost.
	if status := res.Text("Status"); status != "0" && status != "-1551" {
		return payment, fail(res)
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

func (g *Gateway) call(ctx context.Context, service, method string, fields ...[2]string) (pardakht.Response, error) {
	path := "/NewIPGServices/" + service + "/" + service + "Service"

	return pardakht.Send(ctx, pardakht.Request{URL: "https://pec.shaparak.ir" + path + ".asmx", SOAP: &pardakht.SOAP{
		Namespace: "https://pec.Shaparak.ir" + path,
		Method:    method,
		Wrapper:   "requestData",
		Fields:    append([][2]string{{"LoginAccount", g.PIN}}, fields...),
	}})
}

func fail(res pardakht.Response) error {
	code := res.Text("Status")
	if code == "0" {
		code = ""
	}

	return res.Fail(codes, code, cmp.Or(res.Text("Message"), res.Text("faultstring")))
}
