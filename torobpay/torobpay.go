// Package torobpay takes payments in installments through TorobPay.
//
// Documentation: https://storage.torobpay.com/backend/cpg_documents/TorobPayCPG.pdf
package torobpay

import (
	"cmp"
	"context"
	"maps"
	"net/http"
	"net/url"
	"strconv"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one TorobPay account. What is empty comes from the environment:
// TOROBPAY_CLIENT_ID, TOROBPAY_CLIENT_SECRET, TOROBPAY_USERNAME, and
// TOROBPAY_PASSWORD, and TOROBPAY_URL for a test server.
type Gateway struct {
	Name         string
	ClientID     string
	ClientSecret string
	Username     string
	Password     string
	URL          string
}

// New returns the account of the TOROBPAY_ variables.
func New() *Gateway { return &Gateway{} }

// TorobPay uses one number for several things, so each call has its own codes.
var (
	loginCodes = map[string]pardakht.Code{
		"1000": pardakht.InvalidCredentials,
		"1011": pardakht.InvalidCredentials,
		"1017": pardakht.InvalidMerchant,
		"1023": pardakht.InvalidCredentials,
		"1099": pardakht.MerchantInactive,
	}
	startCodes = map[string]pardakht.Code{
		"1000": pardakht.InvalidCredentials,
		"1003": pardakht.InvalidRequest,
		"1011": pardakht.GatewayError,
		"1099": pardakht.MerchantInactive,
	}
	eligibleCodes = map[string]pardakht.Code{
		"1011": pardakht.AmountOutOfRange,
		"1099": pardakht.MerchantInactive,
	}
	paymentCodes = map[string]pardakht.Code{
		"1000": pardakht.InvalidCredentials,
		"1003": pardakht.InvalidRequest,
		"1005": pardakht.PaymentNotFound,
		"1007": pardakht.PaymentNotFound,
		"1016": pardakht.NotAllowed,
		"1048": pardakht.PaymentNotFound,
		"1053": pardakht.InvalidState,
		"1099": pardakht.MerchantInactive,
	}
)

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "torobpay"), Title: "ترب‌پی", Kind: pardakht.PayLater, Min: pardakht.Rial(200_000), Max: pardakht.Rial(1_000_000_000)}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"CLIENT_ID": &g.ClientID, "CLIENT_SECRET": &g.ClientSecret, "USERNAME": &g.Username, "PASSWORD": &g.Password}).
		Optional("URL", &g.URL, "https://cpg.torobpay.com").
		Err()
}

// Eligible asks whether TorobPay takes an amount.
func (g *Gateway) Eligible(ctx context.Context, amount pardakht.Money) (pardakht.Eligibility, error) {
	res, err := g.send(ctx, eligibleCodes, http.MethodGet, "offer/v1/eligible?amount="+strconv.FormatInt(amount.Rial(), 10), nil)
	if err != nil {
		return pardakht.Eligibility{}, err
	}

	return pardakht.Eligibility{Eligible: res.True("eligible"), Title: res.Text("title_message"), Description: res.Text("description")}, nil
}

// Start registers a payment. The items and all of the customer but the email
// are required.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := cart(order)
	maps.Copy(body, map[string]any{
		"mobile":                    order.Mobile(),
		"returnURL":                 order.CallbackURL,
		"transactionId":             order.ID,
		"address":                   order.Customer.Address,
		"postalCode":                order.Customer.PostalCode,
		"customer_full_name":        order.Customer.Name,
		"city":                      order.Customer.City,
		"province":                  order.Customer.Province,
		"registration_phone_number": order.Mobile(),
	})
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, startCodes, http.MethodPost, "payment/v1/token", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: res.Text("paymentToken"), RedirectURL: res.Text("paymentPageUrl")}, nil
}

// cart returns the fields that a new and an updated payment share.
func cart(order pardakht.Order) map[string]any {
	items := make([]map[string]any, len(order.Items))
	for i, item := range order.Items {
		items[i] = map[string]any{"id": item.ID, "name": item.Name, "category": item.Category, "count": item.Count, "amount": item.Price}
	}

	return map[string]any{
		"amount":               order.Amount,
		"discountAmount":       order.Discount,
		"paymentMethodTypeDto": "ONLINE_CREDIT",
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

// Verify asks for the money, within 10 minutes of the payment. TorobPay's
// answer has no amount and a second verify is an error there, so the status
// comes first and tells both.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("transactionId") != payment.ID {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another transactionId")
		}
		if state := callback.Get("state"); state != "OK" {
			return payment, pardakht.Fail(pardakht.NotPaid, state, "")
		}
	}
	res, err := g.send(ctx, paymentCodes, http.MethodGet, "payment/v1/status?paymentToken="+url.QueryEscape(payment.Token), nil)
	if err != nil {
		return payment, err
	}
	if res.Text("transactionId") != payment.ID {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the token is of another payment")
	}
	status := res.Text("status")
	if err := payment.Costs(pardakht.Rial(res.Int("amount")), status == "VERIFY" || status == "SETTLE"); err != nil {
		return payment, err
	}

	switch status {
	case "VERIFY":
		payment.Status, payment.AlreadyVerified = pardakht.StatusVerified, true
	case "SETTLE":
		payment.Status, payment.AlreadyVerified = pardakht.StatusPaid, true
	case "REVERT":
		return payment, pardakht.Fail(pardakht.NotPaid, status, "")
	default:
		if res, err = g.send(ctx, paymentCodes, http.MethodPost, "payment/v1/verify", token(payment)); err != nil {
			return payment, err
		}
		payment.Status = pardakht.StatusVerified
	}
	payment.TrackingCode = res.Text("transactionId")

	return payment, nil
}

// Settle finishes a verified payment. TorobPay does it by itself after 10
// minutes, and calling it again is no error here.
func (g *Gateway) Settle(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	_, err := g.send(ctx, paymentCodes, http.MethodPost, "payment/v1/settle", token(payment))
	if pardakht.CodeOf(err) == pardakht.InvalidState {
		if asked, lost := g.PaymentStatus(ctx, payment); lost == nil && asked.Status == pardakht.StatusPaid {
			err = nil
		}
	}
	if err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// Refund cancels the whole payment. For a part of it, use Update.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	if refund.Amount != payment.Amount {
		return refund, pardakht.Fail(pardakht.Unsupported, "", "TorobPay refunds only a whole payment; use Update for a part")
	}
	res, err := g.send(ctx, paymentCodes, http.MethodPost, "payment/v1/cancel", token(payment))
	if err != nil {
		return refund, err
	}
	refund.Status = pardakht.StatusRefundPending
	refund.TrackingCode = res.Text("transactionId")

	return refund, nil
}

// RefundStatus asks whether the payment is canceled.
func (g *Gateway) RefundStatus(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	payment.Status = pardakht.StatusPaid // REVERT is a refund only of a payment that was paid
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

// Update lowers a settled payment that had no discount.
func (g *Gateway) Update(ctx context.Context, payment pardakht.Payment, order pardakht.Order) (pardakht.Payment, error) {
	body := maps.Clone(token(payment))
	maps.Copy(body, cart(order))
	maps.Copy(body, order.Extra)
	_, err := g.send(ctx, paymentCodes, http.MethodPost, "payment/v1/update", body)

	return payment, err
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, paymentCodes, http.MethodGet, "payment/v1/status?paymentToken="+url.QueryEscape(payment.Token), nil)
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
		// The same word is for a payment that failed and one that was canceled.
		if payment.Paid() || payment.Status == pardakht.StatusRefundPending {
			payment.Status = pardakht.StatusRefunded
		} else {
			payment.Status = pardakht.StatusFailed
		}
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}

	return payment, nil
}

func token(payment pardakht.Payment) map[string]any {
	return map[string]any{"paymentToken": payment.Token}
}

// send returns what is under "response".
func (g *Gateway) send(ctx context.Context, codes map[string]pardakht.Code, method, path string, body map[string]any) (pardakht.Body, error) {
	request := pardakht.Request{Method: method, URL: g.URL + "/api/online/" + path}
	if body != nil {
		request.JSON = body
	}
	res, err := pardakht.Access{Account: []string{g.URL, g.ClientID, g.Username}, Fetch: g.login}.Send(ctx, request)
	if err != nil {
		return pardakht.Body{}, err
	}
	if !res.True("successful") {
		return pardakht.Body{}, res.Fail(codes, res.Text("error", "code"), res.Text("error", "message"))
	}

	return res.At("response"), nil
}

func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:    g.URL + "/api/online/v1/oauth/token",
		Client: httpclient.AcceptJSON().BasicAuth(g.ClientID, g.ClientSecret),
		JSON:   map[string]string{"username": g.Username, "password": g.Password},
	})
	if err != nil {
		return "", 0, err
	}
	token := cmp.Or(res.Text("access_token"), res.Text("response", "access_token"))
	if token == "" {
		return "", 0, res.Fail(loginCodes, res.Text("error", "code"), res.Text("error", "message"))
	}

	return token, time.Hour, nil
}
