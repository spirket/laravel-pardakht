// Package digipay takes payments through Digipay: from the wallet and cards,
// and with credit and buy now, pay later.
//
// Documentation: https://www.mydigipay.com/developers/docs/upg/
package digipay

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

// Gateway is one Digipay account. What is empty comes from the environment:
// DIGIPAY_CLIENT_ID, DIGIPAY_CLIENT_SECRET, DIGIPAY_USERNAME, and
// DIGIPAY_PASSWORD, and DIGIPAY_URL for a test server.
type Gateway struct {
	Name         string
	ClientID     string
	ClientSecret string
	Username     string
	Password     string
	URL          string
}

// New returns the account of the DIGIPAY_ variables.
func New() *Gateway { return &Gateway{} }

// wallet is the type of a purchase whose callback doesn't tell one.
const wallet = "11"

var codes = map[string]pardakht.Code{
	"1054":  pardakht.InvalidRequest,
	"1103":  pardakht.NotAllowed,
	"1121":  pardakht.PaymentNotFound,
	"6024":  pardakht.DuplicateOrder,
	"6312":  pardakht.RefundNotAllowed,
	"6313":  pardakht.RefundFailed,
	"9000":  pardakht.PaymentNotFound,
	"9001":  pardakht.InvalidRequest,
	"9003":  pardakht.VerifyExpired,
	"9004":  pardakht.InProgress,
	"9005":  pardakht.InvalidState,
	"9006":  pardakht.GatewayError,
	"9007":  pardakht.NotPaid,
	"9008":  pardakht.DuplicateOrder,
	"9009":  pardakht.VerifyExpired,
	"9010":  pardakht.GatewayError,
	"9011":  pardakht.UnknownResult,
	"9012":  pardakht.InvalidState,
	"9022":  pardakht.RefundExceedsPayment,
	"9030":  pardakht.InvalidRequest,
	"9031":  pardakht.CustomerNotEligible,
	"9035":  pardakht.RefundNotAllowed,
	"9036":  pardakht.CustomerNotEligible,
	"10205": pardakht.AmountOutOfRange,
}

// refundCodes has the codes that mean something else for a refund.
var refundCodes = func() map[string]pardakht.Code {
	all := maps.Clone(codes)
	all["1121"] = pardakht.RefundNotFound

	return all
}()

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "digipay"), Title: "دیجی‌پی", Kind: pardakht.PayLater}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"CLIENT_ID": &g.ClientID, "CLIENT_SECRET": &g.ClientSecret, "USERNAME": &g.Username, "PASSWORD": &g.Password}).
		Optional("URL", &g.URL, "https://api.mydigipay.com/digipay/api").
		Err()
}

// Start registers a payment. The customer's mobile number is required.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{
		"amount":      order.Amount,
		"cellNumber":  order.Customer.Mobile,
		"providerId":  order.ID,
		"callbackUrl": order.CallbackURL,
	}
	if len(order.Items) > 0 {
		items := make([]map[string]any, len(order.Items))
		for i, item := range order.Items {
			items[i] = map[string]any{
				"productCode": item.ID,
				"brand":       item.Brand,
				"productType": int(item.Kind) + 1,
				"count":       item.Count,
			}
		}
		body["basketDetailsDto"] = map[string]any{"basketId": order.ID[:min(len(order.ID), 30)], "items": items}
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, codes, http.MethodPost, "tickets/business", "11", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: res.Text("ticket"), RedirectURL: res.Text("redirectUrl")}, nil
}

// Verify asks for the money, within 3 minutes of the payment. Digipay gives
// the same answer each time.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	tracking := callback.Get("trackingCode")
	switch {
	case callback == nil && payment.TrackingCode == "":
		// Only the callback has the tracking code. Digipay gives the money
		// back by itself when nobody verifies.
		return payment, pardakht.Fail(pardakht.InProgress, "", "the customer has not come back")
	case callback == nil:
	case len(callback) == 0 || callback.Get("providerId") == "":
		return payment, pardakht.Fail(pardakht.Canceled, "", "")
	case callback.Get("providerId") != payment.ID:
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another providerId")
	case callback.Get("result") == "FAILURE" || tracking == "":
		return payment, pardakht.Fail(pardakht.NotPaid, callback.Get("result"), "")
	case callback.Get("amount") != strconv.FormatInt(payment.Amount.Rial(), 10):
		return payment, pardakht.Fail(pardakht.AmountMismatch, "", "the callback has another amount")
	default:
		payment.TrackingCode = tracking
		payment.Meta = map[string]string{"type": cmp.Or(callback.Get("type"), wallet)}
	}

	res, err := g.send(ctx, codes, http.MethodPost, "purchases/verify", payment.Meta["type"], map[string]any{
		"trackingCode": payment.TrackingCode,
		"providerId":   payment.ID,
	})
	if err != nil {
		return payment, err
	}
	if paid := res.Int("amount"); paid != payment.Amount.Rial() {
		e := pardakht.Fail(pardakht.AmountMismatch, "", "paid "+res.Text("amount"))
		e.Status = pardakht.StatusUnknown // Digipay has the money, so a person must look

		return payment, e
	}
	payment.Status = pardakht.StatusPaid
	payment.Reference = res.Text("rrn")
	payment.Card = res.Text("maskedPan")

	return payment, nil
}

// Refund gives money back. Digipay registers it and does it later.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	body := map[string]any{
		"providerId":       refund.ID,
		"amount":           refund.Amount,
		"saleTrackingCode": payment.TrackingCode,
	}
	if refund.Reason != "" {
		body["description"] = refund.Reason
	}
	res, err := g.send(ctx, codes, http.MethodPost, "refunds", payment.Meta["type"], body)
	if err != nil {
		return refund, err
	}
	refund.Status = pardakht.StatusRefundPending
	refund.TrackingCode = res.Text("trackingCode")

	return refund, nil
}

// RefundStatus asks where a refund stands.
func (g *Gateway) RefundStatus(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	res, err := g.send(ctx, refundCodes, http.MethodGet, "refunds/"+url.PathEscape(refund.ID), payment.Meta["type"], nil)
	if err != nil {
		return refund, err
	}
	refund.TrackingCode = cmp.Or(res.Text("trackingCode"), refund.TrackingCode)
	switch status := res.Text("status"); status {
	case "0":
		refund.Status = pardakht.StatusRefunded
	case "1":
		refund.Status = pardakht.StatusFailed
	case "2":
		refund.Status = pardakht.StatusRefundPending
	default:
		return refund, pardakht.Fail(pardakht.UnknownError, status, "")
	}

	return refund, nil
}

// Deliver tells Digipay that the customer has the goods, which credit and buy
// now, pay later purchases need.
func (g *Gateway) Deliver(ctx context.Context, payment pardakht.Payment, delivery pardakht.Delivery) error {
	_, err := g.send(ctx, codes, http.MethodPost, "purchases/deliver", payment.Meta["type"], map[string]any{
		"deliveryDate":  delivery.At.UnixMilli(),
		"invoiceNumber": delivery.Invoice,
		"trackingCode":  payment.TrackingCode,
		"products":      delivery.Products,
	})

	return err
}

func (g *Gateway) send(ctx context.Context, codes map[string]pardakht.Code, method, path, kind string, body map[string]any) (pardakht.Response, error) {
	request := pardakht.Request{
		Method: method,
		URL:    g.URL + "/" + path + "?type=" + url.QueryEscape(cmp.Or(kind, wallet)),
		Client: httpclient.AcceptJSON().Headers(map[string]string{"Agent": "WEB", "Digipay-Version": "2022-02-02"}),
	}
	if body != nil {
		request.JSON = body
	}
	res, err := pardakht.Access{Account: []string{g.URL, g.ClientID, g.Username}, Fetch: g.login}.Send(ctx, request)
	if err != nil {
		return res, err
	}
	if code := res.Text("result", "status"); !res.OK() || code != "0" {
		return res, res.Fail(codes, code, res.Text("result", "message"))
	}

	return res, nil
}

func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:    g.URL + "/oauth/token",
		Client: httpclient.AcceptJSON().BasicAuth(g.ClientID, g.ClientSecret),
		Form:   url.Values{"username": {g.Username}, "password": {g.Password}, "grant_type": {"password"}},
	})
	if err != nil {
		return "", 0, err
	}
	token := res.Text("access_token")
	if !res.OK() || token == "" {
		return "", 0, res.Fail(codes, res.Text("result", "status"), res.Text("result", "message"))
	}

	return token, time.Duration(res.Int("expires_in")) * time.Second, nil
}
