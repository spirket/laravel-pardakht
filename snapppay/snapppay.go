// Package snapppay takes payments in installments through SnappPay.
//
// SnappPay gives its documentation only to its shops, so this follows the
// packages that work with it.
package snapppay

import (
	"cmp"
	"context"
	"maps"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one SnappPay account. What is empty comes from the environment:
// SNAPPPAY_CLIENT_ID, SNAPPPAY_CLIENT_SECRET, SNAPPPAY_USERNAME, and
// SNAPPPAY_PASSWORD, and SNAPPPAY_URL for a test server.
type Gateway struct {
	Name         string
	ClientID     string
	ClientSecret string
	Username     string
	Password     string
	URL          string
}

// New returns the account of the SNAPPPAY_ variables.
func New() *Gateway { return &Gateway{} }

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "snapppay"), Title: "اسنپ‌پی", Kind: pardakht.PayLater}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"CLIENT_ID": &g.ClientID, "CLIENT_SECRET": &g.ClientSecret, "USERNAME": &g.Username, "PASSWORD": &g.Password}).
		Optional("URL", &g.URL, "https://api.snapppay.ir").
		Err()
}

// Eligible asks whether SnappPay takes an amount.
func (g *Gateway) Eligible(ctx context.Context, amount pardakht.Money) (pardakht.Eligibility, error) {
	res, err := g.send(ctx, http.MethodGet, "offer/v1/eligible?amount="+strconv.FormatInt(amount.Rial(), 10), nil)
	if err != nil {
		return pardakht.Eligibility{}, err
	}

	return pardakht.Eligibility{Eligible: res.True("eligible"), Title: res.Text("title_message"), Description: res.Text("description")}, nil
}

// Start registers a payment. The items and the customer's mobile are required.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := cart(order)
	mobile := order.Customer.Mobile
	if local, ok := strings.CutPrefix(mobile, "0"); ok {
		mobile = "+98" + local
	}
	maps.Copy(body, map[string]any{"mobile": mobile, "returnURL": order.CallbackURL, "transactionId": order.ID})
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, http.MethodPost, "payment/v1/token", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: res.Text("paymentToken"), RedirectURL: res.Text("paymentPageUrl")}, nil
}

// cart returns the fields that a new and an updated payment share.
func cart(order pardakht.Order) map[string]any {
	items := make([]map[string]any, len(order.Items))
	for i, item := range order.Items {
		items[i] = map[string]any{"id": item.ID, "name": item.Name, "category": item.Category, "count": item.Count, "amount": item.Price, "commissionType": 100}
	}

	return map[string]any{
		"amount":               order.Amount,
		"discountAmount":       order.Discount,
		"externalSourceAmount": 0,
		"paymentMethodTypeDto": "INSTALLMENT",
		"cartList": []any{map[string]any{
			"cartId":             order.ID,
			"totalAmount":        order.ItemsTotal(),
			"taxAmount":          order.Tax,
			"isTaxIncluded":      true,
			"shippingAmount":     order.Shipping,
			"isShipmentIncluded": true,
			"cartItems":          items,
		}},
	}
}

// Verify asks for the money. The status comes first, because it tells whether
// an earlier verify, whose answer was lost, did it.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("transactionId") != payment.ID {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another transactionId")
		}
		if state := callback.Get("state"); state != "OK" {
			return payment, pardakht.Fail(pardakht.NotPaid, state, "")
		}
	}
	asked, err := g.PaymentStatus(ctx, payment)
	if err != nil {
		return payment, err
	}
	payment.TrackingCode = payment.ID
	if asked.Paid() {
		payment.Status, payment.AlreadyVerified = asked.Status, true

		return payment, nil
	}
	if asked.Status != pardakht.StatusPending {
		return payment, pardakht.Fail(pardakht.NotPaid, string(asked.Status), "")
	}
	if _, err := g.send(ctx, http.MethodPost, "payment/v1/verify", token(payment)); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusVerified

	return payment, nil
}

// Settle finishes a verified payment. Calling it again is no error.
func (g *Gateway) Settle(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	if _, err := g.send(ctx, http.MethodPost, "payment/v1/settle", token(payment)); err != nil {
		if asked, lost := g.PaymentStatus(ctx, payment); lost != nil || asked.Status != pardakht.StatusPaid {
			return payment, err
		}
	}
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// Reverse gives a verified payment back before it is settled.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	if _, err := g.send(ctx, http.MethodPost, "payment/v1/revert", token(payment)); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

// Refund cancels the whole settled payment. For a part of it, use Update.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	if refund.Amount != payment.Amount {
		return refund, pardakht.Fail(pardakht.Unsupported, "", "SnappPay refunds only a whole payment; use Update for a part")
	}
	res, err := g.send(ctx, http.MethodPost, "payment/v1/cancel", token(payment))
	if err != nil {
		return refund, err
	}
	refund.Status = pardakht.StatusRefundPending
	refund.TrackingCode = res.Text("transactionId")

	return refund, nil
}

// RefundStatus asks whether the payment is canceled.
func (g *Gateway) RefundStatus(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	asked, err := g.PaymentStatus(ctx, payment)
	if err != nil {
		return refund, err
	}
	if asked.Status != pardakht.StatusRefunded {
		return refund, pardakht.Fail(pardakht.RefundNotFound, "", "the payment is not canceled")
	}
	refund.Status = pardakht.StatusRefunded

	return refund, nil
}

// Update lowers a settled payment.
func (g *Gateway) Update(ctx context.Context, payment pardakht.Payment, order pardakht.Order) (pardakht.Payment, error) {
	body := token(payment)
	maps.Copy(body, cart(order))
	maps.Copy(body, order.Extra)
	_, err := g.send(ctx, http.MethodPost, "payment/v1/update", body)

	return payment, err
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, http.MethodGet, "payment/v1/status?paymentToken="+url.QueryEscape(payment.Token), nil)
	if err != nil {
		return payment, err
	}
	switch status := res.Text("status"); status {
	case "PENDING":
		payment.Status = pardakht.StatusPending
	case "VERIFY":
		payment.Status = pardakht.StatusVerified
	case "SETTLE":
		payment.Status = pardakht.StatusPaid
	case "REVERT":
		payment.Status = pardakht.StatusReversed
	case "CANCEL":
		payment.Status = pardakht.StatusRefunded
	case "FAILED":
		payment.Status = pardakht.StatusFailed
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}

	return payment, nil
}

func token(payment pardakht.Payment) map[string]any {
	return map[string]any{"paymentToken": payment.Token}
}

// send returns what is under "response".
func (g *Gateway) send(ctx context.Context, method, path string, body map[string]any) (pardakht.Body, error) {
	request := pardakht.Request{Method: method, URL: g.URL + "/api/online/" + path}
	if body != nil {
		request.JSON = body
	}
	res, err := pardakht.Access{Account: []string{g.URL, g.ClientID, g.Username}, Fetch: g.login}.Send(ctx, request)
	if err != nil {
		return pardakht.Body{}, err
	}
	if !res.True("successful") {
		return pardakht.Body{}, res.Fail(nil, res.Text("errorData", "errorCode"), res.Text("errorData", "message"))
	}

	return res.At("response"), nil
}

func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:    g.URL + "/api/online/v1/oauth/token",
		Client: httpclient.AcceptJSON().BasicAuth(g.ClientID, g.ClientSecret),
		Form:   url.Values{"grant_type": {"password"}, "scope": {"online-merchant"}, "username": {g.Username}, "password": {g.Password}},
	})
	if err != nil {
		return "", 0, err
	}
	token := res.Text("access_token")
	if token == "" {
		return "", 0, pardakht.Fail(pardakht.InvalidCredentials, res.Text("error"), res.Text("error_description"))
	}

	return token, time.Duration(res.Int("expires_in")) * time.Second, nil
}
