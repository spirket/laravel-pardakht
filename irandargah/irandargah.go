// Package irandargah takes payments through IranDargah.
//
// This follows the packages that work with it, which agree on its service.
package irandargah

import (
	"cmp"
	"context"
	"net/url"
	"strconv"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one IranDargah gateway. What is empty comes from the environment:
// IRANDARGAH_MERCHANT_ID, and IRANDARGAH_SANDBOX for tests.
type Gateway struct {
	Name       string
	MerchantID string
	Sandbox    bool
}

// New returns the gateway of the IRANDARGAH_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1":  pardakht.Canceled,
	"-2":  pardakht.InvalidRequest,
	"-10": pardakht.AmountOutOfRange,
	"-11": pardakht.NotPaid, // another amount, which went back
	"-12": pardakht.NotPaid, // another card
	"-13": pardakht.DuplicateOrder,
	"-20": pardakht.PaymentNotFound,
	"-21": pardakht.NotPaid,
	"-22": pardakht.InProgress,
	"-23": pardakht.GatewayError,
	"-30": pardakht.NotPaid, // the money went back
	"-31": pardakht.GatewayError,
	"201": pardakht.InProgress,
	"403": pardakht.InvalidMerchant,
	"404": pardakht.PaymentNotFound,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "irandargah"), Title: "ایران درگاه", Kind: pardakht.Facilitator, Min: pardakht.Rial(10_000)}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	settings := pardakht.ReadSettings(env, g.Info().Name)
	g.Sandbox = g.Sandbox || settings.Bool("SANDBOX")

	return settings.Require(map[string]*string{"MERCHANT_ID": &g.MerchantID}).Err()
}

func (g *Gateway) host() string {
	if g.Sandbox {
		return "https://dargaah.com/sandbox"
	}

	return "https://dargaah.com"
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{URL: g.host() + "/payment", Form: pardakht.Form(map[string]string{
		"merchantID":  g.MerchantID,
		"amount":      strconv.FormatInt(order.Amount.Rial(), 10),
		"callbackURL": order.CallbackURL,
		"orderId":     order.ID,
		"mobile":      order.Customer.Mobile,
		"description": order.Description,
	}, order.Extra)})
	if err != nil {
		return pardakht.Payment{}, err
	}
	if res.Text("status") != "200" {
		return pardakht.Payment{}, fail(res)
	}
	token := res.Text("authority")

	return pardakht.Payment{Token: token, RedirectURL: g.host() + "/ird/startpay/" + token}, nil
}

// Verify asks for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("authority") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another authority")
		}
		if code := callback.Get("code"); code == "-1" {
			return payment, pardakht.Fail(pardakht.Canceled, code, callback.Get("message"))
		} else if code != "100" {
			return payment, pardakht.Fail(pardakht.NotPaid, code, callback.Get("message"))
		}
	}
	res, err := pardakht.Send(ctx, pardakht.Request{URL: g.host() + "/verification", JSON: map[string]any{
		"merchantID": g.MerchantID,
		"authority":  payment.Token,
		"amount":     payment.Amount,
		"orderId":    payment.ID,
	}})
	if err != nil {
		return payment, err
	}
	// The gateway compares the amount itself. 101 is a payment that an earlier
	// call verified.
	status := res.Text("status")
	if status != "100" && status != "101" {
		return payment, fail(res)
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("refId")
	payment.Card = res.Text("cardNumber")
	payment.AlreadyVerified = status == "101"

	return payment, nil
}

func fail(res pardakht.Response) error {
	return res.Fail(codes, res.Text("status"), res.Text("message"))
}
