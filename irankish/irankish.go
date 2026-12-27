// Package irankish takes payments through IranKish.
//
// This follows the packages that work with it, which agree on its service.
package irankish

import (
	"bytes"
	"cmp"
	"context"
	"crypto/aes"
	"crypto/cipher"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/x509"
	"encoding/base64"
	"encoding/hex"
	"errors"
	"fmt"
	"maps"
	"net/url"
	"regexp"
	"time"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

const host = "https://ikc.shaparak.ir"

// Gateway is one IranKish terminal. What is empty comes from the environment:
// IRANKISH_TERMINAL_ID, IRANKISH_ACCEPTOR_ID, IRANKISH_PASSWORD, and
// IRANKISH_PUBLIC_KEY.
type Gateway struct {
	Name       string
	TerminalID string
	AcceptorID string
	Password   string
	PublicKey  string // the PEM that IranKish gives, on one line or more
}

// New returns the terminal of the IRANKISH_ variables.
func New() *Gateway { return &Gateway{} }

var codes = map[string]pardakht.Code{
	"02": pardakht.NotPaid, // it was reversed
	"03": pardakht.InvalidMerchant,
	"17": pardakht.Canceled,
	"25": pardakht.PaymentNotFound,
	"30": pardakht.InvalidRequest,
	"40": pardakht.Unsupported,
	"57": pardakht.NotAllowed,
	"58": pardakht.NotAllowed,
	"61": pardakht.AmountOutOfRange,
	"63": pardakht.InvalidCredentials,
	"64": pardakht.InvalidRequest,
	"86": pardakht.GatewayError,
	"94": pardakht.DuplicateOrder,
	"96": pardakht.GatewayError,
	"97": pardakht.InvalidCredentials,
}

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "irankish"), Title: "ایران‌کیش", Kind: pardakht.Bank}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).
		Require(map[string]*string{"TERMINAL_ID": &g.TerminalID, "ACCEPTOR_ID": &g.AcceptorID, "PASSWORD": &g.Password, "PUBLIC_KEY": &g.PublicKey}).
		Err()
}

// Start registers a payment.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	envelope, err := g.envelope(order.Amount)
	if err != nil {
		return pardakht.Payment{}, pardakht.Fail(pardakht.InvalidCredentials, "", err.Error())
	}
	request := map[string]any{
		"acceptorId":       g.AcceptorID,
		"terminalId":       g.TerminalID,
		"transactionType":  "Purchase",
		"amount":           order.Amount,
		"requestId":        pardakht.Number(order.ID),
		"requestTimestamp": time.Now().Unix(),
		"revertUri":        order.CallbackURL,
		"billInfo":         nil,
		"paymentId":        nil,
	}
	maps.Copy(request, order.Extra)
	res, err := pardakht.Send(ctx, pardakht.Request{URL: host + "/api/v3/tokenization/make", JSON: map[string]any{"authenticationEnvelope": envelope, "request": request}})
	if err != nil {
		return pardakht.Payment{}, err
	}
	token := res.Text("result", "token")
	if res.Text("responseCode") != "00" || token == "" {
		return pardakht.Payment{}, fail(res)
	}

	return pardakht.Payment{Token: token, RedirectURL: host + "/iuiv3/IPG/Index/", RedirectFields: map[string]string{"tokenIdentity": token}}, nil
}

// Verify asks for the money. IranKish knows the payment by its token and the
// two numbers of the callback.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("token") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another token")
		}
		if code := callback.Get("responseCode"); code == "17" {
			return payment, pardakht.Fail(pardakht.Canceled, code, "")
		} else if code != "00" {
			return payment, pardakht.Fail(pardakht.NotPaid, code, "")
		}
		receipt := callback.Get("retrievalReferenceNumber")
		if receipt == "" {
			return payment, pardakht.Fail(pardakht.NotPaid, "", "the callback has no retrievalReferenceNumber")
		}
		if err := pardakht.Claim(ctx, payment, receipt); err != nil {
			return payment, err
		}
		payment.Reference = receipt
		payment.Card = callback.Get("maskedPan")
		payment.Meta = map[string]string{"trace": callback.Get("systemTraceAuditNumber")}
	}
	if payment.Reference == "" {
		return payment, pardakht.Fail(pardakht.InProgress, "", "only the callback has the receipt")
	}
	res, err := pardakht.Send(ctx, pardakht.Request{URL: host + "/api/v3/confirmation/purchase", JSON: map[string]any{
		"terminalId":               g.TerminalID,
		"retrievalReferenceNumber": payment.Reference,
		"systemTraceAuditNumber":   payment.Meta["trace"],
		"tokenIdentity":            payment.Token,
	}})
	if err != nil {
		return payment, err
	}
	if res.Text("responseCode") != "00" || !res.True("status") {
		return payment, fail(res)
	}
	if res.Text("result", "amount") != "" {
		if err := payment.Took(pardakht.Rial(res.Int("result", "amount"))); err != nil {
			return payment, err
		}
	}
	payment.Status = pardakht.StatusPaid
	payment.TrackingCode = payment.Reference

	return payment, nil
}

func fail(res pardakht.Response) error {
	code := res.Text("responseCode")
	if code == "00" {
		code = ""
	}

	return res.Fail(codes, code, res.Text("description"))
}

var pemLine = regexp.MustCompile(`-----[^-]+-----|\\n|\s`)

// envelope proves who asks: the terminal, the password, and the amount, which a
// new AES key encrypts, and that key, which the public key encrypts.
func (g *Gateway) envelope(amount pardakht.Money) (map[string]string, error) {
	secret, err := hex.DecodeString(fmt.Sprintf("%s%s%012d00", g.TerminalID, g.Password, amount.Rial()))
	if err != nil {
		return nil, errors.New("the terminal ID and the password must be hex digits")
	}
	der, err := base64.StdEncoding.DecodeString(pemLine.ReplaceAllString(g.PublicKey, ""))
	if err != nil {
		return nil, errors.New("the public key is not a PEM")
	}
	parsed, _ := x509.ParsePKIXPublicKey(der)
	public, ok := parsed.(*rsa.PublicKey)
	if !ok {
		return nil, errors.New("the public key is not an RSA key")
	}

	random := make([]byte, 2*aes.BlockSize)
	_, _ = rand.Read(random) // never fails
	key, iv := random[:aes.BlockSize], random[aes.BlockSize:]
	padding := aes.BlockSize - len(secret)%aes.BlockSize
	secret = append(secret, bytes.Repeat([]byte{byte(padding)}, padding)...)
	block, err := aes.NewCipher(key)
	if err != nil {
		return nil, err
	}
	cipher.NewCBCEncrypter(block, iv).CryptBlocks(secret, secret)
	hash := sha256.Sum256(secret)
	data, err := rsa.EncryptPKCS1v15(rand.Reader, public, append(bytes.Clone(key), hash[:]...)) //nolint:staticcheck // the gateway reads no other padding
	if err != nil {
		return nil, err
	}

	return map[string]string{"data": hex.EncodeToString(data), "iv": hex.EncodeToString(iv)}, nil
}
