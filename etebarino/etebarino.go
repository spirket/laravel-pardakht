// Package etebarino takes payments with the credit of Etebarino.
//
// Etebarino gives its documentation only to its shops, so this follows the
// packages that work with it.
package etebarino

import (
	"cmp"
	"context"
	"encoding/json"
	"maps"
	"net/url"
	"strings"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

const host = "https://api.etebarino.com/public/merchant/"

// Gateway is one Etebarino terminal. What is empty comes from the environment:
// ETEBARINO_MERCHANT_CODE, ETEBARINO_TERMINAL_CODE, ETEBARINO_USERNAME, and
// ETEBARINO_PASSWORD.
type Gateway struct {
	Name         string
	MerchantCode string
	TerminalCode string
	Username     string
	Password     string
}

// New returns the terminal of the ETEBARINO_ variables.
func New() *Gateway { return &Gateway{} }

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "etebarino"), Title: "اعتبارینو", Kind: pardakht.PayLater}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"MERCHANT_CODE": &g.MerchantCode, "TERMINAL_CODE": &g.TerminalCode, "USERNAME": &g.Username, "PASSWORD": &g.Password}).
		Err()
}

// Start registers a payment. An item's category is the product group that
// Etebarino gave the shop.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := g.body(order.ID)
	maps.Copy(body, map[string]any{"description": order.Description, "returnUrl": order.CallbackURL, "paymentItems": lines(order)})
	maps.Copy(body, order.Extra)
	res, err := pardakht.Send(ctx, pardakht.Request{URL: host + "request-payment", JSON: body})
	if err != nil {
		return pardakht.Payment{}, err
	}
	// The answer is the token itself, with or without quotes.
	token := cmp.Or(res.Text(), res.Text("token"))
	if token == "" && !strings.HasPrefix(res.Raw, "{") && !strings.HasPrefix(res.Raw, "[") {
		token = strings.TrimSpace(res.Raw)
	}
	if !res.OK() || token == "" {
		return pardakht.Payment{}, res.Fail(nil, "", res.Text("message"))
	}

	return pardakht.Payment{Token: token, RedirectURL: "https://panel.etebarino.com/gateway/public/ipg?token=" + url.QueryEscape(token)}, nil
}

// lines returns what the customer pays for. Etebarino takes their total, so
// they are one line when the items alone are not the amount.
func lines(order pardakht.Order) []map[string]any {
	list, total := make([]map[string]any, len(order.Items)), int64(0)
	for i, item := range order.Items {
		amount := item.Price.Rial() * int64(item.Count)
		list[i] = map[string]any{"productGroup": item.Category, "amount": amount, "description": item.Name}
		total += amount
	}
	if total == order.Amount.Rial() {
		return list
	}
	group := ""
	if len(order.Items) > 0 {
		group = order.Items[0].Category
	}

	return []map[string]any{{"productGroup": group, "amount": order.Amount, "description": order.Description}}
}

// Verify asks for the money, with the receipt that only the callback has.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		switch result := callback.Get("result"); strings.ToLower(result) {
		case "", "ok":
		case "canceled_by_user":
			return payment, pardakht.Fail(pardakht.Canceled, result, "")
		default:
			return payment, pardakht.Fail(pardakht.NotPaid, result, "")
		}
		if order := callback.Get("merchantRefCode"); order != "" && order != pardakht.Number(payment.ID) {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another merchantRefCode")
		}
		receipt := callback.Get("referenceCode")
		if receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, "", "the callback has no referenceCode")
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	body := g.body(payment.ID)
	body["referenceCode"] = payment.Reference
	res, err := pardakht.Send(ctx, pardakht.Request{URL: host + "verify-payment", JSON: body})
	if err != nil {
		return payment, err
	}
	if !res.OK() {
		return payment, res.Fail(nil, "", res.Text("message"))
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Reference

	return payment, nil
}

func (g *Gateway) body(id string) map[string]any {
	return map[string]any{
		"merchantCode":    g.MerchantCode,
		"terminalCode":    g.TerminalCode,
		"terminalUser":    g.Username,
		"terminalPass":    g.Password,
		"merchantRefCode": json.Number(pardakht.Number(id)),
	}
}
