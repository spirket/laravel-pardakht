// Package zarinpal takes payments through Zarinpal.
//
// Documentation: https://www.zarinpal.com/docs/paymentGateway/
package zarinpal

import (
	"cmp"
	"context"
	"maps"
	"net/url"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Zarinpal account. What is empty comes from the environment:
// ZARINPAL_MERCHANT_ID, or SHOP2_MERCHANT_ID for the Name shop2.
type Gateway struct {
	Name       string
	MerchantID string
	// AccessToken and TerminalID are for refunds: ZARINPAL_ACCESS_TOKEN, a token
	// of the panel, and ZARINPAL_TERMINAL_ID, the gateway's number there.
	AccessToken string
	TerminalID  string
	// Sandbox pays with no money. ZARINPAL_SANDBOX sets it.
	Sandbox bool
}

// New returns the account of the ZARINPAL_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-9":  pardakht.InvalidRequest,
	"-10": pardakht.InvalidMerchantOrIP,
	"-11": pardakht.MerchantInactive,
	"-12": pardakht.TooManyRequests,
	"-13": pardakht.NotAllowed,
	"-14": pardakht.InvalidCallbackURL,
	"-15": pardakht.MerchantInactive,
	"-16": pardakht.NotAllowed,
	"-17": pardakht.NotAllowed,
	"-18": pardakht.NotAllowed,
	"-19": pardakht.NotAllowed,
	"-40": pardakht.InvalidRequest,
	"-41": pardakht.AmountOutOfRange,
	"-50": pardakht.AmountMismatch,
	"-51": pardakht.NotPaid,
	"-52": pardakht.GatewayError,
	"-53": pardakht.PaymentNotFound,
	"-54": pardakht.PaymentNotFound,
	"-55": pardakht.PaymentNotFound,
	"-60": pardakht.RefundNotAllowed,
	"-61": pardakht.InvalidState,
	"-62": pardakht.InvalidIP,
	"-63": pardakht.RefundExpired,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "zarinpal"), Title: "زرین‌پال", Kind: pardakht.Facilitator, Max: pardakht.Toman(100_000_000), PayerChecks: []pardakht.PayerCheck{pardakht.PayerCard}, HashesCards: true}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	settings := pardakht.ReadSettings(env, g.Info().Name)
	g.Sandbox = g.Sandbox || settings.Bool("SANDBOX")

	return settings.
		Require(map[string]*string{"MERCHANT_ID": &g.MerchantID}).
		Optional("ACCESS_TOKEN", &g.AccessToken, "").
		Optional("TERMINAL_ID", &g.TerminalID, "").
		Err()
}

func (g *Gateway) url(path string) string {
	if g.Sandbox {
		return "https://sandbox.zarinpal.com/pg/" + path
	}

	return "https://payment.zarinpal.com/pg/" + path
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	metadata := map[string]any{"order_id": order.ID}
	if order.Mobile() != "" {
		metadata["mobile"] = order.Mobile()
	}
	if order.Customer.Email != "" {
		metadata["email"] = order.Customer.Email
	}
	body := map[string]any{
		"amount":       order.Amount,
		"currency":     "IRR",
		"description":  cmp.Or(order.Description, order.ID),
		"callback_url": order.CallbackURL,
		"metadata":     metadata,
	}
	maps.Copy(body, order.Extra)
	if card := order.Payer.Card(); card != "" {
		switch own := body["metadata"].(type) {
		case map[string]any:
			metadata = maps.Clone(own)
		case map[string]string:
			metadata = map[string]any{}
			for name, value := range own {
				metadata[name] = value
			}
		}
		metadata["card_pan"] = card
		body["metadata"] = metadata
	}
	data, err := g.send(ctx, "request", body)
	if err != nil {
		return pardakht.Payment{}, err
	}
	authority := data.Text("authority")

	return pardakht.Payment{Token: authority, RedirectURL: g.url("StartPay/" + authority)}, nil
}

// Verify asks for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback == nil {
		// Verify calls a payment failed whose customer is still at the bank,
		// so without a callback the status comes first.
		asked, err := g.PaymentStatus(ctx, payment)
		switch {
		case err != nil:
			return payment, err
		case asked.Status == pardakht.StatusFailed:
			return payment, pardakht.Fail(pardakht.NotPaid, asked.Meta["status"], "")
		case asked.Meta["status"] == "IN_BANK":
			return payment, pardakht.Fail(pardakht.InProgress, "IN_BANK", "")
		}
	} else if callback.Get("Authority") != payment.Token {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another Authority")
	} else if callback.Get("Status") != "OK" {
		return payment, pardakht.Fail(pardakht.Canceled, callback.Get("Status"), "")
	}

	data, err := g.send(ctx, "verify", map[string]any{"amount": payment.Amount, "currency": "IRR", "authority": payment.Token})
	if err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = data.Text("ref_id")
	payment.Card = data.Text("card_pan")
	payment.CardHash = data.Text("card_hash")
	payment.AlreadyVerified = data.Text("code") == "101"

	return payment, nil
}

// Reverse undoes a payment within 30 minutes. The server's IP must be set in
// the Zarinpal panel.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	if _, err := g.send(ctx, "reverse", map[string]any{"authority": payment.Token}); err != nil {
		return payment, err
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	data, err := g.send(ctx, "inquiry", map[string]any{"authority": payment.Token})
	if err != nil {
		return payment, err
	}
	status := data.Text("status")
	payment.Meta = map[string]string{"status": status}
	switch status {
	case "VERIFIED":
		payment.Status = pardakht.StatusPaid
	case "PAID", "IN_BANK":
		payment.Status = pardakht.StatusPending
	case "FAILED":
		payment.Status = pardakht.StatusFailed
	case "REVERSED":
		payment.Status = pardakht.StatusReversed
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, status, "")
	}

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, method string, body map[string]any) (pardakht.Body, error) {
	body["merchant_id"] = g.MerchantID
	res, err := pardakht.Send(ctx, pardakht.Request{URL: g.url("v4/payment/" + method + ".json"), JSON: body})
	if err != nil {
		return pardakht.Body{}, err
	}
	data := res.At("data")
	if code := data.Text("code"); code == "100" || code == "101" {
		return data, nil
	}
	// inquiry says "errors": {"authority": ["Invalid authority.", "-54"]}.
	code := cmp.Or(res.Text("errors", "code"), data.Text("code"))
	if list := res.List("errors", "authority"); len(list) > 0 {
		code = list[len(list)-1].Text()
	}

	return data, res.Fail(codes, code, cmp.Or(res.Text("errors", "message"), res.Text("message"), data.Text("message")))
}
