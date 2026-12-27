// Package tara takes payments with the credit of Tara 360.
//
// Tara gives its documentation only to its shops, so this follows the packages
// that work with it.
package tara

import (
	"cmp"
	"context"
	"maps"
	"net/url"
	"time"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Tara account. What is empty comes from the environment:
// TARA_USERNAME and TARA_PASSWORD, TARA_SERVICE_ID for the service that Tara
// gave the shop, and TARA_URL for a test server.
type Gateway struct {
	Name      string
	Username  string
	Password  string
	ServiceID string
	URL       string
}

// New returns the account of the TARA_ variables.
func New() *Gateway { return &Gateway{} }

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "tara"), Title: "تارا", Kind: pardakht.PayLater}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"USERNAME": &g.Username, "PASSWORD": &g.Password}).
		Optional("SERVICE_ID", &g.ServiceID, "101").
		Optional("URL", &g.URL, "https://pay.tara360.ir").
		Err()
}

// Start registers a payment. The items and the customer's mobile are required.
// Tara also asks for the customer's IP, which Extra can have as "ip".
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	items := make([]map[string]any, 0, len(order.Items)+1)
	for _, item := range order.Items {
		items = append(items, line(item.ID, item.Name, item.Category, item.Count, item.Price))
	}
	if order.Shipping != (pardakht.Money{}) {
		items = append(items, line("shipping", "هزینه ارسال", "", 1, order.Shipping))
	}
	body := map[string]any{
		"ip":                  "UNKNOWN",
		"amount":              order.Amount,
		"mobile":              order.Customer.Mobile,
		"orderId":             order.ID,
		"callBackUrl":         order.CallbackURL,
		"vat":                 order.Tax,
		"additionalData":      cmp.Or(order.Description, order.ID),
		"serviceAmountList":   []any{map[string]any{"serviceId": g.ServiceID, "amount": order.Amount}},
		"taraInvoiceItemList": items,
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "getToken", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("token")
	ip, _ := body["ip"].(string)

	return pardakht.Payment{
		Token:          token,
		Meta:           map[string]string{"ip": ip},
		RedirectURL:    g.URL + "/pay/api/ipgPurchase",
		RedirectFields: map[string]string{"token": token, "username": g.Username},
	}, nil
}

func line(id, name, category string, count int, price pardakht.Money) map[string]any {
	return map[string]any{"code": id, "name": name, "count": count, "unit": 5, "fee": price, "group": "1", "groupTitle": cmp.Or(category, "کالاهای عمومی"), "data": ""}
}

// Verify asks for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if token := callback.Get("token"); token != "" && token != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another token")
		}
		if result := callback.Get("result"); result != "0" {
			return payment, pardakht.Fail(pardakht.NotPaid, result, callback.Get("desc"))
		}
	}
	res, err := g.send(ctx, "purchaseVerify", map[string]any{"ip": payment.Meta["ip"], "token": payment.Token})
	if err != nil {
		return payment, err
	}
	if res.Text("amount") != "" {
		if err := payment.Took(pardakht.Rial(res.Int("amount"))); err != nil {
			return payment, err
		}
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("rrn")

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Response, error) {
	res, err := pardakht.Access{Account: []string{g.URL, g.Username}, Fetch: g.login}.Send(ctx, pardakht.Request{URL: g.URL + "/pay/api/" + path, JSON: body})
	if err != nil {
		return res, err
	}
	if code := res.Text("result"); code != "0" {
		return res, res.Fail(nil, code, res.Text("description"))
	}

	return res, nil
}

// login gets a token. Tara doesn't tell how long it lives, and a 401 brings a
// new one.
func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{URL: g.URL + "/pay/api/v2/authenticate", JSON: map[string]string{"username": g.Username, "password": g.Password}})
	if err != nil {
		return "", 0, err
	}
	token := res.Text("accessToken")
	if token == "" {
		return "", 0, pardakht.Fail(pardakht.InvalidCredentials, res.Text("result"), res.Text("description"))
	}

	return token, 30 * time.Minute, nil
}
