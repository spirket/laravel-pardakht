// Package jibit takes payments through Jibit's payment gateway (PPG), sends
// payouts with its Cobank, and makes inquiries with its Identicator (IDE).
//
// Documentation: https://napi.jibit.ir/ppg/v3/static/docs and
// https://developers.jibit.ir
package jibit

import (
	"cmp"
	"context"
	"maps"
	"net/http"
	"net/url"
	"time"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway is one Jibit account. Each product has its own keys, and one product
// is enough. What is empty comes from the environment: JIBIT_API_KEY and
// JIBIT_SECRET_KEY for payments, JIBIT_INQUIRY_API_KEY and
// JIBIT_INQUIRY_SECRET_KEY, and JIBIT_PAYOUT_API_KEY and
// JIBIT_PAYOUT_SECRET_KEY.
type Gateway struct {
	Name             string
	APIKey           string
	SecretKey        string
	InquiryAPIKey    string
	InquirySecretKey string
	PayoutAPIKey     string
	PayoutSecretKey  string
	// PayoutIBAN is the account that payouts leave, from JIBIT_PAYOUT_IBAN. The
	// balance needs it.
	PayoutIBAN string
	// PayerChecks is what Jibit turned on for the account to check of an order's
	// payer, from JIBIT_PAYER_CHECKS: national_code,cards.
	PayerChecks []pardakht.PayerCheck
}

// New returns the account of the JIBIT_ variables.
func New() *Gateway { return &Gateway{} }

const base = "https://napi.jibit.ir/ppg/v3/"

var codes = map[string]pardakht.Code{
	"ip.not_trusted":                            pardakht.InvalidIP,
	"untrusted_client_ip.no_whitelist":          pardakht.InvalidIP,
	"security.bad_credentials":                  pardakht.InvalidCredentials,
	"security.auth_required":                    pardakht.InvalidCredentials,
	"token.verification_failed":                 pardakht.InvalidCredentials,
	"client.not_active":                         pardakht.MerchantInactive,
	"amount.not_enough":                         pardakht.AmountOutOfRange,
	"amount_plus_wage.permitted_value_exceeded": pardakht.AmountOutOfRange,
	"daily_limitation.reached":                  pardakht.NotAllowed,
	"callbackUrl.is_required":                   pardakht.InvalidCallbackURL,
	"callbackUrl.is_invalid":                    pardakht.InvalidCallbackURL,
	"clientReferenceNumber.duplicated":          pardakht.DuplicateOrder,
	"too_many_requests":                         pardakht.TooManyRequests,
	"web.invalid_or_missing_body":               pardakht.InvalidRequest,
	"purchase.not_found":                        pardakht.PaymentNotFound,
	"purchase.invalid_state":                    pardakht.InvalidState,
	"purchase.already_reversed":                 pardakht.InvalidState,
	"purchase.refunded":                         pardakht.InvalidState,
	"purchase.not_reversible":                   pardakht.RefundNotAllowed,
	"reverse.is_not_enabled":                    pardakht.RefundNotAllowed,
	"reverse.not_supported":                     pardakht.RefundNotAllowed,
	"refund.not_supported":                      pardakht.RefundNotAllowed,
	"balances.not_enough":                       pardakht.RefundFailed,
	"transfer.not_found":                        pardakht.RefundNotFound,
	"server.error":                              pardakht.GatewayError,
}

// Info returns the name and limits.
func (g *Gateway) Info() pardakht.Info {
	kind := pardakht.Facilitator
	if g.APIKey == "" {
		kind = pardakht.Services
	}

	return pardakht.Info{Name: cmp.Or(g.Name, "jibit"), Title: "جیبیت", Kind: kind, Min: pardakht.Rial(5_000), Max: pardakht.Rial(2_000_000_000), PayerChecks: g.PayerChecks}
}

// Configure reads the settings.
func (g *Gateway) Configure(env *config.Env) error {
	return pardakht.ReadSettings(env, g.Info().Name).RequireAny(
		map[string]*string{"API_KEY": &g.APIKey, "SECRET_KEY": &g.SecretKey},
		map[string]*string{"INQUIRY_API_KEY": &g.InquiryAPIKey, "INQUIRY_SECRET_KEY": &g.InquirySecretKey},
		map[string]*string{"PAYOUT_API_KEY": &g.PayoutAPIKey, "PAYOUT_SECRET_KEY": &g.PayoutSecretKey},
	).Optional("PAYOUT_IBAN", &g.PayoutIBAN, "").PayerChecks(&g.PayerChecks, pardakht.PayerNationalCode, pardakht.PayerCards).Err()
}

// Start registers a payment. Jibit takes an order's ID only once.
func (g *Gateway) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	body := map[string]any{"amount": order.Amount, "currency": "IRR", "callbackUrl": order.CallbackURL, "clientReferenceNumber": order.ID}
	if order.Mobile() != "" {
		body["payerMobileNumber"] = order.Mobile()
	}
	if order.Description != "" {
		body["description"] = order.Description
	}
	maps.Copy(body, order.Extra)
	// Only what is on, because Jibit says nothing about the others.
	for _, check := range g.Info().Enforces(order.Payer) {
		if check == pardakht.PayerNationalCode {
			body["payerNationalCode"] = order.Payer.NationalCode
		} else {
			body["payerCardNumbers"] = order.Payer.Cards
		}
	}
	res, err := g.send(ctx, http.MethodPost, "purchases", body)
	if err != nil {
		return pardakht.Payment{}, err
	}

	return pardakht.Payment{Token: cmp.Or(res.Text("purchaseIdStr"), res.Text("purchaseId")), RedirectURL: res.Text("pspSwitchingUrl")}, nil
}

// Verify asks for the money. Jibit's answer has only a status, so the purchase
// comes first with the amount and the bank's number.
func (g *Gateway) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	if callback != nil {
		if callback.Get("purchaseId") != payment.Token {
			return payment, pardakht.Fail(pardakht.CallbackMismatch, "", "the callback has another purchaseId")
		}
		if callback.Get("status") == "FAILED" {
			reason := callback.Get("failReason")
			if reason == "CANCELLED_BY_USER" {
				return payment, pardakht.Fail(pardakht.Canceled, reason, "")
			}

			return payment, pardakht.Fail(pardakht.NotPaid, reason, "")
		}
	}
	purchase, err := g.purchase(ctx, payment)
	if err != nil {
		return payment, err
	}
	if purchase.Int("amount") != payment.Amount.Rial() {
		return payment, pardakht.Fail(pardakht.AmountMismatch, "", "the payment is of "+purchase.Text("amount"))
	}
	payment.TrackingCode = cmp.Or(purchase.Text("pspRrn"), purchase.Text("pspRRN"), callback.Get("pspRRN"))
	payment.Card = cmp.Or(purchase.Text("pspMaskedCardNumber"), callback.Get("payerMaskedCardNumber"))
	payment.CardHash = purchase.Text("pspHashedCardNumber")

	switch state := purchase.Text("state"); state {
	case "SUCCESS", "MANUALLY_SUCCESS":
		payment.Status, payment.AlreadyVerified = pardakht.StatusPaid, true

		return payment, nil
	case "IN_PROGRESS":
		return payment, pardakht.Fail(pardakht.InProgress, state, "")
	case "FAILED":
		return payment, pardakht.Fail(pardakht.NotPaid, state, "")
	case "EXPIRED":
		return payment, pardakht.Fail(pardakht.VerifyExpired, state, "")
	case "REVERSED":
		return payment, pardakht.Fail(pardakht.InvalidState, state, "")
	}

	res, err := g.send(ctx, http.MethodPost, "purchases/"+url.PathEscape(payment.Token)+"/verify", nil)
	if err != nil {
		return payment, err
	}
	switch status := res.Text("status"); status {
	case "SUCCESSFUL", "ALREADY_VERIFIED":
		payment.Status, payment.AlreadyVerified = pardakht.StatusPaid, status == "ALREADY_VERIFIED"
	case "FAILED":
		return payment, pardakht.Fail(pardakht.NotPaid, status, "")
	case "NOT_VERIFIABLE":
		return payment, pardakht.Fail(pardakht.InvalidState, status, "")
	default:
		return payment, pardakht.Fail(pardakht.UnknownResult, status, "")
	}

	return payment, nil
}

// Reverse undoes a payment, for the accounts that can.
func (g *Gateway) Reverse(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.send(ctx, http.MethodPost, "purchases/reverse", map[string]any{"purchaseId": payment.Token, "clientReferenceNumber": payment.ID})
	if err != nil {
		return payment, err
	}
	switch status := res.Text("status"); status {
	case "SUCCESSFUL", "ALREADY_REVERSED":
		payment.Status = pardakht.StatusReversed
	case "NOT_REVERSIBLE":
		return payment, pardakht.Fail(pardakht.RefundNotAllowed, status, "")
	case "FAILED":
		return payment, pardakht.Fail(pardakht.RefundFailed, status, "")
	default:
		return payment, pardakht.Fail(pardakht.UnknownResult, status, "")
	}

	return payment, nil
}

// Refund gives back all or a part of a payment.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	res, err := g.send(ctx, http.MethodPost, "purchases/refund", map[string]any{
		"purchaseId":            payment.Token,
		"clientReferenceNumber": payment.ID,
		"amount":                refund.Amount,
	})
	if err != nil {
		return refund, err
	}
	refund.TrackingCode = res.Text("transferId")
	if refund.TrackingCode == "" {
		return refund, pardakht.Fail(pardakht.UnknownResult, "", "the answer has no transferId")
	}
	refund.Status = pardakht.StatusRefundPending

	return refund, nil
}

// RefundStatus asks where a refund stands. Jibit doesn't take the refund's own
// ID, so when the answer to a part of a payment was lost and there is another
// refund of the same amount, a person must look in Jibit's panel.
func (g *Gateway) RefundStatus(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	res, err := g.send(ctx, http.MethodGet, "purchases/refunds/"+url.PathEscape(payment.Token), nil)
	if err != nil {
		return refund, err
	}
	if !res.Has("transfers") {
		return refund, pardakht.Fail(pardakht.UnknownError, "", "the answer has no transfers")
	}
	for _, transfer := range res.List("transfers") {
		id := cmp.Or(transfer.Text("transferID"), transfer.Text("transferId"))
		if refund.TrackingCode == "" && transfer.Int("amount") == refund.Amount.Rial() {
			if refund.Amount != payment.Amount {
				return refund, pardakht.Fail(pardakht.UnknownResult, "", "there is a refund of this amount, and it may be another one: "+id)
			}
		} else if refund.TrackingCode == "" || id != refund.TrackingCode {
			continue
		}
		refund.TrackingCode = id
		switch transfer.Text("state") {
		case "TRANSFERRED":
			refund.Status = pardakht.StatusRefunded
		case "FAILED", "MANUALLY_FAILED", "CANCELLED":
			refund.Status = pardakht.StatusFailed
		default:
			refund.Status = pardakht.StatusRefundPending
		}

		return refund, nil
	}

	return refund, pardakht.Fail(pardakht.RefundNotFound, "", "")
}

// PaymentStatus asks where a payment stands.
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	purchase, err := g.purchase(ctx, payment)
	if err != nil {
		return payment, err
	}
	switch state := purchase.Text("state"); state {
	case "SUCCESS", "MANUALLY_SUCCESS":
		payment.Status = pardakht.StatusPaid
	case "IN_PROGRESS", "READY_TO_VERIFY":
		payment.Status = pardakht.StatusPending
	case "FAILED", "EXPIRED":
		payment.Status = pardakht.StatusFailed
	case "REVERSED":
		payment.Status = pardakht.StatusReversed
	case "UNKNOWN":
		payment.Status = pardakht.StatusUnknown
	default:
		return payment, pardakht.Fail(pardakht.UnknownError, state, "")
	}

	return payment, nil
}

func (g *Gateway) purchase(ctx context.Context, payment pardakht.Payment) (pardakht.Body, error) {
	res, err := g.send(ctx, http.MethodGet, "purchases?purchaseId="+url.QueryEscape(payment.Token), nil)
	if err != nil {
		return pardakht.Body{}, err
	}
	found := res.List("elements")
	if len(found) == 0 {
		return pardakht.Body{}, pardakht.Fail(pardakht.PaymentNotFound, "", "")
	}

	return found[0], nil
}

func (g *Gateway) send(ctx context.Context, method, path string, body map[string]any) (pardakht.Response, error) {
	request := pardakht.Request{Method: method, URL: base + path}
	if body != nil {
		request.JSON = body
	}
	res, err := pardakht.Access{Account: []string{base, g.APIKey}, Fetch: g.login}.Send(ctx, request)
	if err == nil && !res.OK() {
		err = fail(res)
	}

	return res, err
}

func fail(res pardakht.Response) error {
	if errors := res.List("errors"); len(errors) > 0 {
		return res.Fail(codes, errors[0].Text("code"), errors[0].Text("message"))
	}

	return res.Fail(codes, "", "")
}

func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	return login(ctx, base+"tokens", g.APIKey, g.SecretKey, fail)
}

func login(ctx context.Context, address, apiKey, secretKey string, fail func(pardakht.Response) error) (string, time.Duration, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{URL: address, JSON: map[string]string{"apiKey": apiKey, "secretKey": secretKey}})
	if err != nil {
		return "", 0, err
	}
	token := res.Text("accessToken")
	if token == "" {
		return "", 0, fail(res)
	}

	return token, 24 * time.Hour, nil
}
