// Package sepal takes payments through Sepal.
//
// Documentation: https://sepal.ir/docs
package sepal

import (
	"cmp"
	"context"
	"maps"
	"net/url"
	"strings"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Sepal account. What is empty comes from the environment:
// SEPAL_API_KEY.
type Gateway struct {
	Name   string
	APIKey string
	// Sandbox pays with no money. SEPAL_SANDBOX sets it.
	Sandbox bool
}

// New returns the account of the SEPAL_ variables.
func New() *Gateway { return &Gateway{} }

// Sepal's answers have no codes, only these messages.
var messages = map[string]pardakht.Code{
	"اطلاعات درگاه معتبر نیست":                                pardakht.InvalidMerchant,
	"کلید وب سرویس معتبر نیست":                                pardakht.InvalidMerchant,
	"حساب کاربری درگاه غیرفعال است":                           pardakht.MerchantInactive,
	"ترمینال فعال برای این درگاه یافت نشد":                    pardakht.MerchantInactive,
	"مبلغ کمتر از حداقل مجاز یا بیش از سقف مجاز است":          pardakht.AmountOutOfRange,
	"آدرس بازگشت درگاه با آدرس ثبت شده در سیستم مطابقت ندارد": pardakht.InvalidCallbackURL,
	"مقدار ip معتبر نیست":                                     pardakht.InvalidIP,
	"شماره پرداخت معتبر نیست":                                 pardakht.PaymentNotFound,
	"تراکنش پرداخت آنلاین یافت نشد":                           pardakht.PaymentNotFound,
	"شماره فاکتور مطابقت ندارد":                               pardakht.CallbackMismatch,
	"متاسفانه پرداخت تایید نشد":                               pardakht.NotPaid,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "sepal"), Title: "سپال", Kind: pardakht.Facilitator, Min: pardakht.Rial(100_000)}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	settings := pardakht.ReadSettings(env, g.Info().Name)
	g.Sandbox = g.Sandbox || settings.Bool("SANDBOX")

	return settings.Require(map[string]*string{"API_KEY": &g.APIKey}).Err()
}

func (g *Gateway) url(path string) string {
	if g.Sandbox {
		return "https://payment.sepal.ir/api/v1/sandbox/" + path + "/"
	}

	return "https://payment.sepal.ir/api/v1/payment/" + path + "/"
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"amount": order.Amount, "callbackUrl": order.CallbackURL, "callbackMethod": "get", "invoiceNumber": order.ID}
	customer := order.Customer
	for name, value := range map[string]string{"payerName": customer.Name, "payerMobile": customer.Mobile, "payerEmail": customer.Email, "description": order.Description} {
		if value != "" {
			body[name] = value
		}
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "request", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	number := res.Text("paymentNumber")

	return pardakht.Payment{Token: number, RedirectURL: g.url(number)}, nil
}

// Verify asks for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback == nil {
		// Without a callback the customer may still be at the bank, which
		// verify doesn't tell.
		res, err := g.send(ctx, "state", map[string]any{"paymentNumber": payment.Token})
		if err != nil {
			return payment, err
		}
		switch state, label := res.Text("item", "state"), res.Text("item", "stateLabel"); state {
		case "2", "12":
			return payment, pardakht.Fail(pardakht.InProgress, state, label)
		case "3":
			return payment, pardakht.Fail(pardakht.NotPaid, state, label)
		case "4":
			return payment, pardakht.Fail(pardakht.Canceled, state, label)
		case "9":
			return payment, pardakht.Fail(pardakht.VerifyExpired, state, label)
		}
	} else if callback.Get("paymentNumber") != payment.Token {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another paymentNumber")
	} else if status := callback.Get("status"); status != "1" {
		return payment, pardakht.Fail(pardakht.NotPaid, status, "")
	}

	res, err := g.send(ctx, "verify", map[string]any{"paymentNumber": payment.Token, "invoiceNumber": payment.ID})
	if err != nil {
		return payment, err
	}
	if err := payment.Took(pardakht.Rial(res.Int("amount"))); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("referenceNumber")
	payment.Card = res.Text("cardNumber")
	payment.AlreadyVerified = res.True("alreadyVerified")

	return payment, nil
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, "state", map[string]any{"paymentNumber": payment.Token})
	if err != nil {
		return payment, err
	}
	switch state := res.Text("item", "state"); state {
	case "1":
		payment.Status = pardakht.StatusPaid
	case "2", "12", "13":
		payment.Status = pardakht.StatusPending
	case "3", "9":
		payment.Status = pardakht.StatusFailed
	case "4":
		payment.Status = pardakht.StatusCanceled
	case "7":
		payment.Status = pardakht.StatusReversed
	case "5", "6", "8", "10", "11":
		payment.Status = pardakht.StatusUnknown
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, state, res.Text("item", "stateLabel"))
	}

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, method string, body map[string]any) (pardakht.Response, error) {
	body["apiKey"] = g.APIKey
	res, err := pardakht.Send(ctx, pardakht.Request{URL: g.url(method), JSON: body})
	if err != nil {
		return res, err
	}
	if !res.True("status") {
		message := strings.TrimSpace(res.Text("message"))
		if code, known := messages[message]; known {
			return res, pardakht.Fail(code, "", message)
		}

		return res, res.Fail(nil, "", message)
	}

	return res, nil
}
