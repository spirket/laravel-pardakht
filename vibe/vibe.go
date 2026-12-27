// Package vibe takes payments with the credit of Vibe.
//
// Vibe gives its documentation only to its shops, so this follows the packages
// that work with it.
package vibe

import (
	"cmp"
	"context"
	"maps"
	"net/url"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

const host = "https://credit.vibe.ir/merchants/api/v1/orders/"

// Gateway is one Vibe shop. What is empty comes from the environment:
// VIBE_API_KEY.
type Gateway struct {
	Name   string
	APIKey string
}

// New returns the shop of the VIBE_ variables.
func New() *Gateway { return &Gateway{} }

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "vibe"), Title: "وایب", Kind: pardakht.PayLater}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).Require(map[string]*string{"API_KEY": &g.APIKey}).Err()
}

// Start registers a payment. The items are required.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	items := make([]map[string]any, len(order.Items))
	for i, item := range order.Items {
		items[i] = map[string]any{"id": item.ID, "name": item.Name, "price": item.Price, "quantity": item.Count, "discount": 0, "category": item.Category}
	}
	body := map[string]any{
		"order_id":     order.ID,
		"cart_amount":  order.Amount,
		"callback_url": order.CallbackURL,
		"data": map[string]any{
			"goods_amount": order.Amount.Rial() - order.Tax.Rial(),
			"tax":          order.Tax,
			"items":        items,
		},
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	page := res.Text("payment_url")
	if page == "" {
		return pardakht.Payment{}, fail(res)
	}

	return pardakht.Payment{Token: order.ID, RedirectURL: page}, nil
}

// Verify asks for the money. Vibe's answer has no amount: it is the one that
// the order was registered with.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if result := callback.Get("result"); callback != nil && result != "OK" {
		return payment, pardakht.Fail(pardakht.NotPaid, result, "")
	}
	res, err := g.send(ctx, "verify", map[string]any{"order_id": payment.ID, "ref_id": cmp.Or(callback.Get("ref_id"), payment.ID)})
	if err != nil {
		return payment, err
	}
	if !res.True("status") && res.Text("status") != "1" && res.Text("status") != "OK" {
		return payment, fail(res)
	}
	if res.Text("order_id") != payment.ID {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the answer has another order_id")
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = cmp.Or(res.Text("ref_id"), payment.ID)

	return payment, nil
}

func fail(res pardakht.Response) error {
	return res.Fail(nil, res.Text("code"), res.Text("message"))
}

func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Response, error) {
	return pardakht.Send(ctx, pardakht.Request{URL: host + path, Client: httpclient.AcceptJSON().Header("X-API-Key", g.APIKey), JSON: body})
}
