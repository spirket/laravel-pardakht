// Package asanpardakht takes payments through Asan Pardakht (AP).
//
// This follows the packages that work with its REST service.
package asanpardakht

import (
	"cmp"
	"context"
	"encoding/json"
	"maps"
	"net/http"
	"net/url"
	"strconv"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Asan Pardakht account. What is empty comes from the
// environment: ASANPARDAKHT_USERNAME, ASANPARDAKHT_PASSWORD, and
// ASANPARDAKHT_MERCHANT_CONFIG_ID.
type Gateway struct {
	Name             string
	Username         string
	Password         string
	MerchantConfigID string
}

// New returns the account of the ASANPARDAKHT_ variables.
func New() *Gateway { return &Gateway{} }

// Asan Pardakht's codes are HTTP statuses, and each call has its own.
var (
	startCodes = map[string]pardakht.Code{
		"400": pardakht.InvalidRequest,
		"401": pardakht.InvalidCredentials,
		"471": pardakht.NotAllowed,
		"473": pardakht.InvalidCredentials,
		"474": pardakht.InvalidIP,
		"475": pardakht.InvalidRequest,
		"476": pardakht.InvalidRequest,
		"477": pardakht.InvalidRequest,
		"478": pardakht.InvalidRequest,
		"479": pardakht.InvalidRequest,
		"480": pardakht.InvalidRequest,
		"481": pardakht.InvalidRequest,
		"482": pardakht.InvalidRequest,
		"483": pardakht.InvalidRequest,
		"485": pardakht.InvalidRequest,
		"486": pardakht.AmountOutOfRange,
		"487": pardakht.NotAllowed,
		"488": pardakht.InvalidCallbackURL,
		"489": pardakht.DuplicateOrder,
		"490": pardakht.MerchantInactive,
		"492": pardakht.InvalidRequest,
	}
	resultCodes = map[string]pardakht.Code{
		"401": pardakht.InvalidCredentials,
		"471": pardakht.NotAllowed,
		"472": pardakht.NotPaid,
		"473": pardakht.InvalidCredentials,
		"474": pardakht.InvalidIP,
	}
	codes = map[string]pardakht.Code{
		"400": pardakht.InvalidRequest,
		"401": pardakht.InvalidCredentials,
		"471": pardakht.NotPaid,
		"472": pardakht.InvalidState,
		"473": pardakht.InvalidState,
		"474": pardakht.NotPaid, // it is going back
		"475": pardakht.InvalidState,
		"476": pardakht.NotPaid,
		"477": pardakht.NotAllowed,
		"478": pardakht.Canceled,
		"571": pardakht.InProgress,
		"572": pardakht.UnknownResult,
		"573": pardakht.GatewayError,
	}
)

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "asanpardakht"), Title: "آسان پرداخت", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"USERNAME": &g.Username, "PASSWORD": &g.Password, "MERCHANT_CONFIG_ID": &g.MerchantConfigID}).
		Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{
		"serviceTypeId":           1,
		"merchantConfigurationId": g.MerchantConfigID,
		"localInvoiceId":          json.Number(pardakht.Number(order.ID)),
		"amountInRials":           order.Amount,
		"localDate":               time.Now().In(pardakht.Tehran).Format("20060102 150405"),
		"callbackURL":             order.CallbackURL,
		"additionalData":          order.Description,
		"paymentId":               "0",
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, startCodes, http.MethodPost, "Token", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text()
	fields := map[string]string{"RefId": token}
	if order.Customer.Mobile != "" {
		fields["mobileap"] = order.Customer.Mobile
	}

	return pardakht.Payment{Token: token, RedirectURL: "https://asan.shaparak.ir", RedirectFields: fields}, nil
}

// Verify asks what the customer paid, and then for the money. The callback
// tells nothing that the gateway doesn't. Without Settle after it, the money
// goes back.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	res, err := g.send(ctx, resultCodes, http.MethodGet, "TranResult?merchantConfigurationId="+url.QueryEscape(g.MerchantConfigID)+"&localInvoiceId="+pardakht.Number(payment.ID), nil)
	if err != nil {
		if callback == nil && res.Status == 472 {
			err = pardakht.Fail(pardakht.InProgress, "472", res.Text())
		}

		return payment, err
	}
	if res.Int("amount") != payment.Amount.Rial() {
		return payment, pardakht.Fail(pardakht.AmountMismatch, "", "the payment is of "+res.Text("amount"))
	}
	payment.Reference = res.Text("payGateTranID")
	payment.TrackingCode = res.Text("rrn")
	payment.Card = res.Text("cardNumber")

	payment.Status = pardakht.StatusVerified
	switch res, err = g.act(ctx, "Verify", payment); {
	case err == nil:
	case res.Status == 472:
		payment.AlreadyVerified = true
	case res.Status == 473, res.Status == 475:
		payment.Status, payment.AlreadyVerified = pardakht.StatusPaid, true
	default:
		payment.Status = pardakht.StatusPending

		return payment, err
	}

	return payment, nil
}

// Settle finishes a verified payment. Calling it again is no error.
func (g *Gateway) Settle(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	if res, err := g.act(ctx, "Settlement", payment); err != nil && res.Status != 473 && res.Status != 475 {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// Reverse gives the whole payment back before it is settled.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	if res, err := g.act(ctx, "Reverse", payment); err != nil && res.Status != 474 && res.Status != 476 {
		return payment, err
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

func (g *Gateway) act(ctx context.Context, path string, payment pardakht.Payment) (pardakht.Response, error) {
	return g.send(ctx, codes, http.MethodPost, path, map[string]any{
		"merchantConfigurationId": g.MerchantConfigID,
		"payGateTranId":           json.Number(cmp.Or(payment.Reference, "0")),
	})
}

func (g *Gateway) send(ctx context.Context, codes map[string]pardakht.Code, method, path string, body map[string]any) (pardakht.Response, error) {
	request := pardakht.Request{
		Method: method,
		URL:    "https://ipgrest.asanpardakht.ir/v1/" + path,
		Client: httpclient.AcceptJSON().Header("usr", g.Username).Header("pwd", g.Password),
	}
	if body != nil {
		request.JSON = body
	}
	res, err := pardakht.Send(ctx, request)
	if err == nil && res.Status != http.StatusOK {
		err = res.Fail(codes, strconv.Itoa(res.Status), res.Text())
	}

	return res, err
}
