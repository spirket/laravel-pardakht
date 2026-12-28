// Package payping takes payments through PayPing.
//
// Documentation: https://docs.payping.ir
package payping

import (
	"cmp"
	"context"
	"maps"
	"net/http"
	"net/url"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one PayPing account. What is empty comes from the environment:
// PAYPING_TOKEN.
type Gateway struct {
	Name  string
	Token string
}

// New returns the account of the PAYPING_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"101": pardakht.InvalidRequest,
	"102": pardakht.MerchantInactive,
	"103": pardakht.InvalidCredentials,
	"104": pardakht.AmountOutOfRange,
	"105": pardakht.InvalidCallbackURL,
	"106": pardakht.GatewayError,
	"107": pardakht.InvalidRequest,
	"108": pardakht.GatewayError,
	"109": pardakht.UnknownResult,
	"111": pardakht.MerchantInactive,
	"112": pardakht.NotAllowed,
	"113": pardakht.InvalidRequest,
	"114": pardakht.GatewayError,
	"115": pardakht.InvalidState,
	"121": pardakht.NotPaid,
	"122": pardakht.PaymentNotFound,
	"126": pardakht.InvalidState,
	"127": pardakht.Canceled,
	"130": pardakht.GatewayError,
	"131": pardakht.InvalidState,
	"132": pardakht.InvalidState,
	"133": pardakht.InvalidRequest,
	"134": pardakht.RefundNotAllowed,
	"135": pardakht.RefundExpired,
	"137": pardakht.AmountMismatch,
	"155": pardakht.UnknownResult,
	"156": pardakht.UnknownResult,
	"166": pardakht.InvalidIP,
	"167": pardakht.AmountOutOfRange,
	"168": pardakht.MerchantInactive,
	"169": pardakht.InvalidRequest,
	"170": pardakht.VerifyExpired,
	"171": pardakht.InvalidState,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "payping"), Title: "پی‌پینگ", Kind: pardakht.Facilitator, Toman: true}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"TOKEN": &g.Token}).Err()
}

// Start registers a payment. [Gateway.Reverse] needs isReversible in the
// order's Extra.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"amount": order.Amount.Toman(), "returnUrl": order.CallbackURL, "clientRefId": order.ID}
	customer := order.Customer
	for name, value := range map[string]string{"payerIdentity": cmp.Or(order.Mobile(), customer.Email), "payerName": customer.Name, "description": order.Description} {
		if value != "" {
			body[name] = value
		}
	}
	maps.Copy(body, order.Extra)
	if order.Payer.NationalCode != "" {
		body["nationalCode"] = order.Payer.NationalCode
	}
	res, err := g.send(ctx, "pay", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	if !res.OK() {
		return pardakht.Payment{}, fail(res)
	}

	return pardakht.Payment{Token: res.Text("paymentCode"), RedirectURL: res.Text("url")}, nil
}

// Verify asks for the money, within 10 minutes of the payment. It needs the
// paymentRefId that only the callback has, and keeps it in the payment's Meta
// for the next time.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		data := pardakht.Parse([]byte(callback.Get("data")))
		paid := callback.Get("status") == "1"
		if code := data.Text("paymentCode"); code != payment.Token && (paid || code != "") {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another paymentCode")
		}
		if !paid {
			code := callback.Get("errorCode")

			return payment, pardakht.Fail(cmp.Or(codes[code], pardakht.NotPaid), code, "")
		}
		payment.Meta = map[string]string{"payment_ref_id": data.Text("paymentRefId")}
		payment.Card = data.Text("cardNumber")
	}
	if payment.Meta["payment_ref_id"] == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "PayPing can't verify a payment without its callback")
	}

	body := reference(payment)
	body["amount"] = payment.Amount.Toman()
	res, err := g.send(ctx, "pay/verify", body)
	if err != nil {
		return payment, err
	}
	switch code := res.Text("metaData", "code"); {
	case code == "110" || code == "123":
		payment.AlreadyVerified = true
	case res.Status == 202 || res.Status == 502:
		// The bank has not answered PayPing yet.
		return payment, pardakht.Fail(pardakht.UnknownResult, cmp.Or(code, res.Text("status")), res.Text("title"))
	case !res.OK():
		return payment, fail(res)
	}
	if !payment.AlreadyVerified && !res.Has("amount") && !res.Has("paymentRefId") && !res.Has("cardNumber") {
		return payment, pardakht.Fail(pardakht.UnknownResult, "", "the answer has nothing of the payment")
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Meta["payment_ref_id"]
	payment.Card = cmp.Or(res.Text("cardNumber"), payment.Card)
	payment.CardHash = res.Text("cardHashPan")

	return payment, nil
}

// Reverse undoes a payment within 30 minutes, when it started with
// isReversible.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "pay/reverse", reference(payment))
	if err != nil {
		return payment, err
	}
	if !res.OK() {
		return payment, fail(res)
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

// PaymentStatus asks where a payment stands. PayPing's documentation explains
// only the status of a paid one.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "report/"+url.PathEscape(payment.Token), nil)
	switch status := res.Text("paymentStatus"); {
	case err != nil:
		return payment, err
	case res.Status == http.StatusNotFound:
		return payment, pardakht.Fail(pardakht.PaymentNotFound, "404", "")
	case !res.OK():
		return payment, fail(res)
	case res.Text("reverse", "reversedOn") != "":
		payment.Status = pardakht.StatusReversed
	case status == "25":
		payment.Status = pardakht.StatusPaid
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "PayPing doesn't explain this status")
	}

	return payment, nil
}

func reference(payment pardakht.Payment) map[string]any {
	return map[string]any{"paymentRefId": payment.Meta["payment_ref_id"], "paymentCode": payment.Token}
}

func fail(res pardakht.Response) error {
	message := res.Text("title")
	if errors := res.List("metaData", "errors"); len(errors) > 0 {
		message = errors[0].Text("message")
	}

	return res.Fail(codes, res.Text("metaData", "code"), message)
}

func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Response, error) {
	request := pardakht.Request{Method: http.MethodGet, URL: "https://api.payping.ir/v3/" + path, Client: httpclient.AcceptJSON().Token(g.Token)}
	if body != nil {
		request.Method, request.JSON = http.MethodPost, body
	}

	return pardakht.Send(ctx, request)
}
