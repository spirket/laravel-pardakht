// Package nextpay takes payments through NextPay, and has its payouts and
// inquiries.
//
// Documentation: https://nextpay.org/nx/docs, and docs-withdraw and docs-inquiry
// beside it
package nextpay

import (
	"cmp"
	"context"
	"fmt"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one NextPay account. What is empty comes from the environment:
// NEXTPAY_API_KEY for payments, NEXTPAY_WID and NEXTPAY_AUTH for payouts, and
// NEXTPAY_INQUIRY_API for inquiries. One of the three is enough.
type Gateway struct {
	Name       string
	APIKey     string
	WID        string // the number of the payout service in the panel
	Auth       string // its secret
	InquiryAPI string
}

// New returns the account of the NEXTPAY_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1":  pardakht.InProgress,
	"-2":  pardakht.NotPaid,
	"-3":  pardakht.InProgress,
	"-4":  pardakht.Canceled,
	"-20": pardakht.InvalidRequest,
	"-21": pardakht.InvalidRequest,
	"-22": pardakht.InvalidRequest,
	"-23": pardakht.InvalidRequest,
	"-24": pardakht.AmountMismatch,
	"-25": pardakht.InvalidState,
	"-26": pardakht.InvalidRequest,
	"-27": pardakht.InvalidRequest,
	"-28": pardakht.InvalidRequest,
	"-29": pardakht.InvalidRequest,
	"-30": pardakht.AmountOutOfRange,
	"-31": pardakht.MerchantInactive,
	"-32": pardakht.InvalidCallbackURL,
	"-33": pardakht.InvalidCredentials,
	"-34": pardakht.PaymentNotFound,
	"-35": pardakht.InvalidCredentials,
	"-37": pardakht.PaymentNotFound,
	"-38": pardakht.PaymentNotFound,
	"-39": pardakht.InvalidCredentials,
	"-40": pardakht.MerchantInactive,
	"-42": pardakht.GatewayError,
	"-43": pardakht.MerchantInactive,
	"-44": pardakht.GatewayError,
	"-45": pardakht.MerchantInactive,
	"-46": pardakht.InvalidRequest,
	"-47": pardakht.InvalidCredentials,
	"-48": pardakht.NotAllowed,
	"-49": pardakht.InvalidState,
	"-50": pardakht.InvalidMerchant,
	"-51": pardakht.InvalidMerchant,
	"-52": pardakht.MerchantInactive,
	"-72": pardakht.GatewayError,
	"-73": pardakht.InvalidCallbackURL,
	"-90": pardakht.InvalidState,
	"-91": pardakht.RefundFailed,
	"-92": pardakht.RefundFailed,
	"-93": pardakht.RefundFailed,
	"-94": pardakht.NotAllowed,
}

func init() {
	for code := 60; code <= 71; code++ {
		codes["-"+strconv.Itoa(code)] = pardakht.InvalidRequest
	}
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	kind := pardakht.Facilitator
	if g.APIKey == "" {
		kind = pardakht.Services
	}

	return pardakht.Info{Name: cmp.Or(g.Name, "nextpay"), Title: "نکست‌پی", Kind: kind, PayerChecks: []pardakht.PayerCheck{pardakht.PayerCard}}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).RequireAny(
		map[string]*string{"API_KEY": &g.APIKey},
		map[string]*string{"WID": &g.WID, "AUTH": &g.Auth},
		map[string]*string{"INQUIRY_API": &g.InquiryAPI},
	).Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	form := map[string]string{
		"order_id":       order.ID,
		"amount":         strconv.FormatInt(order.Amount.Rial(), 10),
		"currency":       "IRR",
		"callback_uri":   order.CallbackURL,
		"customer_phone": order.Mobile(),
		"payer_name":     order.Customer.Name,
		"payer_desc":     order.Description,
	}
	for name, value := range order.Extra {
		form[name] = fmt.Sprint(value)
	}
	if card := order.Payer.Card(); card != "" {
		form["allowed_card"] = card
	}
	res, err := g.send(ctx, "token", "-1", form)
	if err != nil {
		return pardakht.Payment{}, err
	}
	id := res.Text("trans_id")

	return pardakht.Payment{Token: id, RedirectURL: "https://nextpay.org/nx/gateway/payment/" + id}, nil
}

// Verify asks for the money, within 10 minutes of the payment. The callback
// doesn't tell how it went, so NextPay is always asked.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil && callback.Get("trans_id") != payment.Token {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another trans_id")
	}
	res, err := g.send(ctx, "verify", "0", transaction(payment))
	if err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("Shaparak_Ref_Id")
	payment.Card = res.Text("card_holder")

	return payment, nil
}

// Reverse gives the whole payment back, within 20 minutes of [Gateway.Verify].
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	form := transaction(payment)
	form["refund_request"] = "yes_money_back"
	if _, err := g.send(ctx, "verify", "-90", form); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

func transaction(payment pardakht.Payment) map[string]string {
	return map[string]string{"trans_id": payment.Token, "amount": strconv.FormatInt(payment.Amount.Rial(), 10), "currency": "IRR"}
}

// send returns the answer when its code is ok, which differs per call.
func (g *Gateway) send(ctx context.Context, method, ok string, form map[string]string) (pardakht.Response, error) {
	form["api_key"] = g.APIKey
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://nextpay.org/nx/gateway/" + method, Form: pardakht.Form(form)})
	if err != nil {
		return res, err
	}
	if code := res.Text("code"); code != ok {
		return res, res.Fail(codes, code, res.Text("message"))
	}

	return res, nil
}
