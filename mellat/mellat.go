// Package mellat takes payments through Behpardakht, the gateway of Bank Mellat.
//
// This follows the guide of Behpardakht itself, version 1.29.
package mellat

import (
	"cmp"
	"context"
	"net/url"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

const host = "https://bpm.shaparak.ir/pgwchannel/"

// Gateway is one Mellat terminal. What is empty comes from the environment:
// MELLAT_TERMINAL_ID, MELLAT_USERNAME, and MELLAT_PASSWORD.
type Gateway struct {
	Name       string
	TerminalID string
	Username   string
	Password   string
}

// New returns the terminal of the MELLAT_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"17":  pardakht.Canceled,
	"21":  pardakht.InvalidMerchant,
	"23":  pardakht.NotAllowed,
	"24":  pardakht.InvalidCredentials,
	"25":  pardakht.AmountOutOfRange,
	"31":  pardakht.GatewayError,
	"32":  pardakht.InvalidRequest,
	"34":  pardakht.GatewayError,
	"35":  pardakht.InvalidRequest,
	"41":  pardakht.DuplicateOrder,
	"42":  pardakht.PaymentNotFound,
	"44":  pardakht.InvalidState,
	"45":  pardakht.InvalidState,
	"46":  pardakht.InvalidState,
	"47":  pardakht.PaymentNotFound,
	"48":  pardakht.NotPaid, // it was reversed
	"49":  pardakht.RefundNotFound,
	"51":  pardakht.DuplicateOrder,
	"54":  pardakht.PaymentNotFound,
	"55":  pardakht.PaymentNotFound,
	"61":  pardakht.GatewayError,
	"62":  pardakht.InvalidCallbackURL,
	"415": pardakht.NotPaid, // the customer's time ended
	"416": pardakht.GatewayError,
	"417": pardakht.InvalidRequest,
	"418": pardakht.InvalidMerchant,
	"421": pardakht.InvalidIP,
}

// refundCodes are the codes that mean something else for a refund. The other
// errors of the bank's side stay uncertain, and the refund with them.
var refundCodes = map[string]pardakht.Code{
	"12":  pardakht.InsufficientBalance,
	"19":  pardakht.RefundExceedsPayment,
	"46":  pardakht.RefundNotAllowed, // it was not settled
	"47":  pardakht.RefundNotAllowed,
	"111": pardakht.GatewayError,
	"112": pardakht.GatewayError,
	"113": pardakht.GatewayError,
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "mellat"), Title: "به‌پرداخت ملت", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"TERMINAL_ID": &g.TerminalID, "USERNAME": &g.Username, "PASSWORD": &g.Password}).
		Err()
}

// Start registers a payment. Extra can have the "payerId".
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	now := time.Now().In(pardakht.Tehran)
	payer, _ := order.Extra["payerId"].(string)
	code, token, err := g.call(ctx, "bpPayRequest", order.ID,
		[2]string{"amount", strconv.FormatInt(order.Amount.Rial(), 10)},
		[2]string{"localDate", now.Format("20060102")},
		[2]string{"localTime", now.Format("150405")},
		[2]string{"additionalData", order.Description},
		[2]string{"callBackUrl", order.CallbackURL},
		[2]string{"payerId", cmp.Or(payer, "0")},
	)
	if err != nil {
		return pardakht.Payment{}, err
	}
	if code != "0" {
		return pardakht.Payment{}, fail(code)
	}
	fields := map[string]string{"RefId": token}
	if order.Customer.Mobile != "" {
		fields["MobileNo"] = order.Customer.Mobile
	}

	return pardakht.Payment{Token: token, RedirectURL: host + "startpay.mellat", RedirectFields: fields}, nil
}

// Verify asks for the money. Without Settle after it, the money goes back.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("RefId") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another RefId")
		}
		if code := callback.Get("ResCode"); code != "0" {
			return payment, pardakht.Fail(unpaid(code), code, "")
		}
		if callback.Get("SaleOrderId") != pardakht.Number(payment.ID) {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another SaleOrderId")
		}
		receipt := callback.Get("SaleReferenceId")
		if receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, "", "the callback has no SaleReferenceId")
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
		payment.Card = callback.Get("CardHolderPan")
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	code, err := g.sale(ctx, "bpVerifyRequest", payment)
	if err != nil {
		return payment, err
	}
	switch code {
	case "0":
		payment.Status = pardakht.StatusVerified
	case "43":
		payment.Status, payment.AlreadyVerified = pardakht.StatusVerified, true
	case "45":
		payment.Status, payment.AlreadyVerified = pardakht.StatusPaid, true
	default:
		return payment, fail(code)
	}
	payment.TrackingCode = payment.Reference

	return payment, nil
}

// unpaid is the error of a callback that has no payment.
func unpaid(code string) pardakht.Code {
	if code == "17" {
		return pardakht.Canceled
	}

	return pardakht.NotPaid
}

// Settle finishes a verified payment. Calling it again is no error.
func (g *Gateway) Settle(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	code, err := g.sale(ctx, "bpSettleRequest", payment)
	if err != nil {
		return payment, err
	}
	if code != "0" && code != "45" {
		return payment, fail(code)
	}
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// Reverse gives the whole payment back before it is settled, up to 3 hours after
// Verify.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	code, err := g.sale(ctx, "bpReversalRequest", payment)
	if err != nil {
		return payment, err
	}
	// 48 is a reverse whose first answer was lost.
	if code != "0" && code != "48" {
		return payment, fail(code)
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

// PaymentStatus asks where a payment stands. Mellat finds it by the receipt, which only
// the callback has.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	code, err := g.sale(ctx, "bpInquiryRequest", payment)
	if err != nil {
		return payment, err
	}
	switch code {
	case "0", "43", "46": // verified, and not settled
		payment.Status = pardakht.StatusVerified
	case "44": // not verified
		payment.Status = pardakht.StatusPending
	case "45":
		payment.Status = pardakht.StatusPaid
	case "48":
		payment.Status = pardakht.StatusReversed
	default:
		return payment, fail(code)
	}

	return payment, nil
}

// Refund gives back all or a part of a settled payment to the customer's card.
// The refund's id must be another number than the ids of the orders.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	if payment.Reference == "" {
		return refund, pardakht.Fail(pardakht.InvalidState, "", "the payment has no Reference, so it was not verified")
	}
	code, receipt, err := g.call(ctx, "bpRefundRequest", refund.ID,
		[2]string{"saleOrderId", pardakht.Number(payment.ID)},
		[2]string{"saleReferenceId", payment.Reference},
		[2]string{"refundAmount", strconv.FormatInt(refund.Amount.Rial(), 10)},
	)
	if err != nil {
		return refund, err
	}
	if code != "0" {
		if reason, ok := refundCodes[code]; ok {
			return refund, pardakht.Fail(reason, code, "")
		}

		return refund, fail(code)
	}
	refund.Status, refund.TrackingCode = pardakht.StatusRefunded, strings.TrimSpace(receipt)

	return refund, nil
}

// RefundStatus asks where a refund stands. Mellat finds it by the number that
// only the answer of Refund has.
func (g *Gateway) RefundStatus(ctx context.Context, _ pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	if refund.TrackingCode == "" {
		return refund, pardakht.Fail(pardakht.UnknownResult, "", "the refund has no TrackingCode: look for it in Mellat's panel")
	}
	code, _, err := g.call(ctx, "bpRefundInquiryRequest", refund.ID,
		[2]string{"refundOrderId", pardakht.Number(refund.ID)},
		[2]string{"refundReferenceId", refund.TrackingCode},
	)
	if err != nil {
		return refund, err
	}
	if code != "0" {
		return refund, fail(code)
	}
	refund.Status = pardakht.StatusRefunded

	return refund, nil
}

func (g *Gateway) sale(ctx context.Context, method string, payment pardakht.Payment) (string, error) {
	code, _, err := g.call(ctx, method, payment.ID, [2]string{"saleOrderId", pardakht.Number(payment.ID)}, [2]string{"saleReferenceId", payment.Reference})

	return code, err
}

// call returns the two parts of the answer, such as "0,AF82041a2Bf68989c7ff9".
func (g *Gateway) call(ctx context.Context, method, id string, fields ...[2]string) (code, token string, err error) {
	res, err := pardakht.Send(ctx, pardakht.Request{URL: host + "services/pgw", SOAP: &pardakht.SOAP{
		Namespace: "http://interfaces.core.sw.bps.com/",
		Method:    method,
		Fields:    append([][2]string{{"terminalId", g.TerminalID}, {"userName", g.Username}, {"userPassword", g.Password}, {"orderId", pardakht.Number(id)}}, fields...),
	}})
	if err != nil {
		return "", "", err
	}
	code, token, _ = strings.Cut(res.Text("return"), ",")
	if code == "" {
		return "", "", pardakht.Fail(pardakht.GatewayError, "", res.Text("faultstring"))
	}

	return code, token, nil
}

func fail(code string) error {
	return pardakht.Response{Status: 200}.Fail(codes, code, "")
}
