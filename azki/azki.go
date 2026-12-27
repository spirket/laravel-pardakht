// Package azki takes payments in installments through Azki Vam.
//
// Azki gives its documentation only to its shops, so this follows the packages
// that work with it.
package azki

import (
	"bytes"
	"cmp"
	"context"
	"crypto/aes"
	"crypto/cipher"
	"encoding/hex"
	"maps"
	"net/url"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Azki shop. What is empty comes from the environment:
// AZKI_MERCHANT_ID and AZKI_KEY, and AZKI_URL for a test server.
type Gateway struct {
	Name       string
	MerchantID string
	Key        string // 64 hex digits
	URL        string
}

// New returns the shop of the AZKI_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"1":  pardakht.GatewayError,
	"2":  pardakht.PaymentNotFound,
	"4":  pardakht.InvalidRequest,
	"5":  pardakht.PaymentNotFound,
	"15": pardakht.NotAllowed,
	"16": pardakht.InvalidState,
	"17": pardakht.VerifyExpired,
	"18": pardakht.InvalidCredentials,
	"19": pardakht.InvalidState,
	"20": pardakht.CustomerNotEligible,
	"21": pardakht.CustomerNotEligible,
	"28": pardakht.InvalidState,
	"32": pardakht.InvalidRequest,
	"33": pardakht.MerchantInactive,
	"34": pardakht.MerchantInactive,
	"44": pardakht.InvalidRequest,
	"51": pardakht.InvalidRequest,
	"59": pardakht.InvalidState,
	"60": pardakht.InvalidState,
}

// statuses are the numbers of a ticket. 8 is paid and waits for Verify.
var statuses = map[string]pardakht.Status{
	"1": pardakht.StatusPending,
	"2": pardakht.StatusPaid,
	"3": pardakht.StatusReversed,
	"4": pardakht.StatusFailed,
	"5": pardakht.StatusCanceled,
	"6": pardakht.StatusPaid,
	"7": pardakht.StatusFailed,
	"8": pardakht.StatusPending,
	"9": pardakht.StatusPaid,
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "azki"), Title: "ازکی‌وام", Kind: pardakht.PayLater}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"MERCHANT_ID": &g.MerchantID, "KEY": &g.Key}).
		Optional("URL", &g.URL, "https://api.azkivam.com").
		Err()
}

// Start registers a payment. The items and the customer's mobile are required.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	items := make([]map[string]any, len(order.Items))
	for i, item := range order.Items {
		items[i] = map[string]any{"name": item.Name, "count": item.Count, "amount": item.Price, "url": ""}
	}
	body := map[string]any{
		"amount":        order.Amount,
		"redirect_uri":  order.CallbackURL,
		"fallback_uri":  order.CallbackURL,
		"provider_id":   order.ID,
		"mobile_number": order.Customer.Mobile,
		"merchant_id":   g.MerchantID,
		"description":   order.Description,
		"items":         items,
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "/payment/purchase", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: res.Text("ticket_id"), RedirectURL: res.Text("payment_uri")}, nil
}

// Verify asks for the money of a ticket that the customer paid.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if ticket := callback.Get("ticket_id"); ticket != "" && ticket != payment.Token {
		return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another ticket_id")
	}
	number, err := g.status(ctx, payment)
	if err != nil {
		return payment, err
	}
	switch statuses[number] {
	case pardakht.StatusPaid:
		payment.AlreadyVerified = true
	case pardakht.StatusPending:
		if number != "8" {
			return payment, pardakht.Fail(pardakht.InProgress, number, "")
		}
		if _, err := g.send(ctx, "/payment/verify", map[string]any{"ticket_id": payment.Token}); err != nil {
			return payment, err
		}
	case pardakht.StatusCanceled:
		return payment, pardakht.Fail(pardakht.Canceled, number, "")
	case pardakht.StatusFailed, pardakht.StatusReversed:
		return payment, pardakht.Fail(pardakht.NotPaid, number, "")
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, number, "")
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Token

	return payment, nil
}

// Reverse gives the whole payment back.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	_, err := g.send(ctx, "/payment/reverse", map[string]any{"ticket_id": payment.Token, "provider_id": payment.ID})
	// 16 is a reverse whose first answer was lost.
	if failed, ok := err.(*pardakht.Error); err != nil && (!ok || failed.BankCode != "16") {
		return payment, err
	}
	payment.Status = pardakht.StatusReversed

	return payment, nil
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	number, err := g.status(ctx, payment)
	if err != nil {
		return payment, err
	}
	status, known := statuses[number]
	if !known {
		return payment, pardakht.Fail(pardakht.UnknownError, number, "")
	}
	payment.Status = status

	return payment, nil
}

func (g *Gateway) status(ctx context.Context, payment pardakht.Payment) (string, error) {
	res, err := g.send(ctx, "/payment/status", map[string]any{"ticket_id": payment.Token})

	return res.Text("status"), err
}

// send returns what is under "result".
func (g *Gateway) send(ctx context.Context, path string, body map[string]any) (pardakht.Body, error) {
	signature, err := g.sign(path, time.Now())
	if err != nil {
		return pardakht.Body{}, pardakht.Fail(pardakht.InvalidCredentials, "", "the key must be 64 hex digits")
	}
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:    g.URL + path,
		Client: httpclient.AcceptJSON().Header("MerchantId", g.MerchantID).Header("Signature", signature),
		JSON:   body,
	})
	if err != nil {
		return pardakht.Body{}, err
	}
	if code := res.Text("rsCode"); code != "0" {
		return pardakht.Body{}, res.Fail(codes, code, res.Text("message"))
	}

	return res.At("result"), nil
}

// sign encrypts the path, the time, and the method with the key.
func (g *Gateway) sign(path string, now time.Time) (string, error) {
	key, err := hex.DecodeString(g.Key)
	if err != nil {
		return "", err
	}
	block, err := aes.NewCipher(key)
	if err != nil {
		return "", err
	}
	data := []byte(strings.Join([]string{path, strconv.FormatInt(now.Unix(), 10), "POST", g.Key}, "#"))
	padding := aes.BlockSize - len(data)%aes.BlockSize
	data = append(data, bytes.Repeat([]byte{byte(padding)}, padding)...)
	cipher.NewCBCEncrypter(block, make([]byte, aes.BlockSize)).CryptBlocks(data, data)

	return hex.EncodeToString(data), nil
}
