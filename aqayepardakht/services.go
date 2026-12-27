package aqayepardakht

import (
	"cmp"
	"context"
	"maps"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Each service of the account has its own meaning for a code.
var (
	statusCodes = map[string]pardakht.Code{
		"-1": pardakht.InvalidRequest,
		"-2": pardakht.InvalidRequest,
		"-3": pardakht.InvalidRequest,
		"-4": pardakht.InvalidCredentials,
		"-5": pardakht.MerchantInactive,
		"-6": pardakht.PaymentNotFound,
		"-7": pardakht.InvalidCredentials,
		"0":  pardakht.InProgress, // not paid, and the customer may still be at the bank
	}
	balanceCodes = map[string]pardakht.Code{
		"-1": pardakht.InvalidRequest,
		"-2": pardakht.InvalidRequest,
		"-3": pardakht.InvalidCredentials,
		"-4": pardakht.MerchantInactive,
		"-5": pardakht.InvalidCredentials,
	}
	// -8 is not here, because the documentation gives it two meanings.
	payoutCodes = map[string]pardakht.Code{
		"-1":  pardakht.InvalidRequest,
		"-2":  pardakht.InvalidRequest,
		"-3":  pardakht.InvalidCredentials,
		"-4":  pardakht.InvalidCredentials,
		"-5":  pardakht.InvalidRequest,
		"-6":  pardakht.InvalidRequest,
		"-7":  pardakht.InvalidRequest,
		"-9":  pardakht.InvalidRequest,
		"-10": pardakht.InvalidRequest,
		"-11": pardakht.InsufficientBalance,
		"-12": pardakht.InsufficientBalance,
		"-13": pardakht.InvalidRequest,
		"-14": pardakht.InvalidMerchant,
		"-15": pardakht.InvalidMerchant,
		"-16": pardakht.NotAllowed,
		"-17": pardakht.NotAllowed,
		"-18": pardakht.GatewayError,
		"-19": pardakht.NotFound,
		"-20": pardakht.MerchantInactive,
		"-21": pardakht.AmountOutOfRange,
	}
)

// PaymentStatus asks whether the customer paid. Aqaye Pardakht doesn't tell whether the
// payment was verified, so one that isn't paid here stays pending until
// [Gateway.Verify].
func (g *Gateway) PaymentStatus(ctx context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	res, err := g.service(ctx, "transinquiry", statusCodes, map[string]any{"transid": payment.Token})
	if err != nil {
		return payment, err
	}
	if code := res.Text("code"); code != "1" {
		return payment, res.Fail(statusCodes, code, "")
	}
	if payment.Status != pardakht.StatusPaid {
		payment.Status = pardakht.StatusPending
	}

	return payment, nil
}

// SendPayout sends money to an IBAN that is registered in the panel. Aqaye
// Pardakht doesn't take the application's ID.
func (g *Gateway) SendPayout(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	if payout.Amount.Rial()%10 != 0 {
		return payout, pardakht.Fail(pardakht.AmountOutOfRange, "", "Aqaye Pardakht takes only whole tomans")
	}
	body := map[string]any{"amount": payout.Amount.Toman(), "iban": payout.IBAN, "pin": g.Pin}
	maps.Copy(body, payout.Extra)
	res, err := g.service(ctx, "withdraw/request", payoutCodes, body)
	if e, ok := err.(*pardakht.Error); ok && e.BankCode == "-13" { // some accounts must not send it
		delete(body, "pin")
		res, err = g.service(ctx, "withdraw/request", payoutCodes, body)
	}
	if err != nil {
		return payout, err
	}

	return withdrawn(payout, res)
}

// PayoutStatus asks where a payout stands. When the answer of [Gateway.SendPayout]
// was lost there is nothing to ask with, and a person must look in the panel.
func (g *Gateway) PayoutStatus(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	if payout.TrackingCode == "" {
		return payout, pardakht.Fail(pardakht.UnknownResult, "", "look for the payout in Aqaye Pardakht's panel")
	}
	res, err := g.service(ctx, "withdraw/details", payoutCodes, map[string]any{"id": payout.TrackingCode})
	if err != nil {
		return payout, err
	}

	return withdrawn(payout, res)
}

func withdrawn(payout pardakht.Payout, res pardakht.Response) (pardakht.Payout, error) {
	var parts []pardakht.Status
	for _, part := range res.List("data") {
		status := pardakht.StatusUnknown // 3 is blocked, which doesn't tell where the money is
		switch part.Text("status") {
		case "0":
			status = pardakht.StatusPending
		case "1":
			status = pardakht.StatusPaid
		case "2":
			status = pardakht.StatusCanceled
		}
		parts = append(parts, status)
		payout.TrackingCode = cmp.Or(part.Text("id"), payout.TrackingCode)
		payout.Reference = cmp.Or(part.Text("tracking_number"), payout.Reference)
	}
	var err error
	payout.Status, err = pardakht.Together(parts...)

	return payout, err
}

// Balance returns the money in the account.
func (g *Gateway) Balance(ctx context.Context) (pardakht.Money, error) {
	res, err := g.service(ctx, "getmoney", balanceCodes, map[string]any{})

	return pardakht.Toman(res.Int("money")), err
}

// service sends a request of the account, which has a secret of its own.
func (g *Gateway) service(ctx context.Context, path string, codes map[string]pardakht.Code, body map[string]any) (pardakht.Response, error) {
	if g.Account == "" || g.Code == "" {
		return pardakht.Response{}, pardakht.Fail(pardakht.Unsupported, "", "this needs Aqaye Pardakht's ACCOUNT and CODE")
	}
	body["account"], body["code"] = g.Account, g.Code
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://panel.aqayepardakht.ir/api/v2/" + path, JSON: body})
	if err == nil && res.Text("status") != "success" {
		err = res.Fail(codes, res.Text("code"), res.Text("message"))
	}

	return res, err
}
