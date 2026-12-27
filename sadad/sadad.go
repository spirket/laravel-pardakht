// Package sadad takes payments through Sadad, the gateway of Bank Melli.
//
// This follows the packages that work with it, which agree on its service.
package sadad

import (
	"bytes"
	"cmp"
	"context"
	"crypto/des"
	"encoding/base64"
	"encoding/json"
	"maps"
	"net/url"
	"strconv"
	"time"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

const host = "https://sadad.shaparak.ir"

// Gateway is one Sadad terminal. What is empty comes from the environment:
// SADAD_MERCHANT_ID, SADAD_TERMINAL_ID, and SADAD_KEY.
type Gateway struct {
	Name       string
	MerchantID string
	TerminalID string
	Key        string // in base64, as Sadad gives it
}

// New returns the terminal of the SADAD_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"-1":   pardakht.PaymentNotFound,
	"3":    pardakht.MerchantInactive,
	"23":   pardakht.InvalidMerchant,
	"58":   pardakht.NotAllowed,
	"61":   pardakht.AmountOutOfRange,
	"101":  pardakht.VerifyExpired,
	"1000": pardakht.InvalidRequest,
	"1001": pardakht.InvalidRequest,
	"1002": pardakht.GatewayError,
	"1003": pardakht.InvalidIP,
	"1004": pardakht.InvalidMerchant,
	"1005": pardakht.GatewayError,
	"1006": pardakht.GatewayError,
	"1011": pardakht.DuplicateOrder,
	"1012": pardakht.InvalidCredentials,
	"1015": pardakht.GatewayError,
	"1017": pardakht.AmountOutOfRange,
	"1018": pardakht.InvalidRequest,
	"1020": pardakht.MerchantInactive,
	"1023": pardakht.InvalidCallbackURL,
	"1024": pardakht.InvalidRequest,
	"1025": pardakht.InvalidCredentials,
	"1026": pardakht.InvalidRequest,
	"1027": pardakht.InvalidMerchant,
	"1028": pardakht.InvalidMerchant,
	"1029": pardakht.InvalidIP,
	"1030": pardakht.InvalidCallbackURL,
	"1033": pardakht.MerchantInactive,
	"1036": pardakht.InvalidRequest,
	"1037": pardakht.InvalidMerchant,
	"1053": pardakht.InvalidCredentials,
	"1055": pardakht.InvalidRequest,
	"1056": pardakht.GatewayError,
	"1058": pardakht.GatewayError,
	"1064": pardakht.GatewayError,
	"1065": pardakht.GatewayError,
	"1066": pardakht.GatewayError,
	"1068": pardakht.GatewayError,
	"1072": pardakht.InvalidRequest,
	"1101": pardakht.AmountOutOfRange,
	"1103": pardakht.PaymentNotFound,
	"1104": pardakht.InvalidRequest,
	"1105": pardakht.NotPaid, // the money went back
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "sadad"), Title: "سداد ملی", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"MERCHANT_ID": &g.MerchantID, "TERMINAL_ID": &g.TerminalID, "KEY": &g.Key}).
		Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	id := pardakht.Number(order.ID)
	body := map[string]any{
		"MerchantId":     g.MerchantID,
		"TerminalId":     g.TerminalID,
		"Amount":         order.Amount,
		"OrderId":        json.Number(id),
		"LocalDateTime":  time.Now().In(pardakht.Tehran).Format("01/02/2006 3:04:05 pm"),
		"ReturnUrl":      order.CallbackURL,
		"AdditionalData": order.Description,
	}
	if order.Customer.Mobile != "" {
		body["UserId"] = order.Customer.Mobile
	}
	maps.Copy(body, order.Extra)
	res, err := g.send(ctx, "/api/v0/Request/PaymentRequest", body, g.TerminalID+";"+id+";"+strconv.FormatInt(order.Amount.Rial(), 10))
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("Token")

	return pardakht.Payment{Token: token, RedirectURL: host + "/Purchase?Token=" + url.QueryEscape(token)}, nil
}

// Verify asks for the money.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if token := cmp.Or(callback.Get("token"), callback.Get("Token")); token != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another token")
		}
		if code := callback.Get("ResCode"); code != "0" {
			return payment, pardakht.Fail(pardakht.NotPaid, code, callback.Get("Description"))
		}
	}
	res, err := g.send(ctx, "/VPG/api/v0/Advice/Verify", map[string]any{"Token": payment.Token}, payment.Token)
	if err != nil {
		return payment, err
	}
	// Some of its answers have no amount.
	if amount := res.Int("Amount"); amount > 0 {
		if err := payment.Took(pardakht.Rial(amount)); err != nil {
			return payment, err
		}
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = res.Text("SystemTraceNo")
	payment.Reference = res.Text("RetrivalRefNo")
	payment.Card = callback.Get("PrimaryAccNo")

	return payment, nil
}

func (g *Gateway) send(ctx context.Context, path string, body map[string]any, signed string) (pardakht.Response, error) {
	signature, err := g.sign(signed)
	if err != nil {
		return pardakht.Response{}, pardakht.Fail(pardakht.InvalidCredentials, "", "the key must be 24 bytes in base64")
	}
	body["SignData"] = signature
	res, err := pardakht.Send(ctx, pardakht.Request{URL: host + path, JSON: body})
	if err != nil {
		return res, err
	}
	if code := res.Text("ResCode"); code != "0" {
		return res, res.Fail(codes, code, res.Text("Description"))
	}

	return res, nil
}

// sign encrypts text with triple DES, which is what Sadad asks for.
func (g *Gateway) sign(text string) (string, error) {
	key, err := base64.StdEncoding.DecodeString(g.Key)
	if err != nil {
		return "", err
	}
	block, err := des.NewTripleDESCipher(key)
	if err != nil {
		return "", err
	}
	padding := des.BlockSize - len(text)%des.BlockSize
	data := append([]byte(text), bytes.Repeat([]byte{byte(padding)}, padding)...)
	for part := data; len(part) > 0; part = part[des.BlockSize:] {
		block.Encrypt(part, part)
	}

	return base64.StdEncoding.EncodeToString(data), nil
}
