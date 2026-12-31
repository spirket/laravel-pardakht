package zibal

import (
	"context"
	"strings"

	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

var (
	accountCodes = map[string]pardakht.Code{
		"2": pardakht.InvalidCredentials,
		"3": pardakht.InvalidCredentials,
		"4": pardakht.NotAllowed,
		"6": pardakht.InvalidRequest,
		"7": pardakht.InvalidIP,
		"8": pardakht.InvalidCredentials,
	}
	refundCodes = map[string]pardakht.Code{
		"1":   pardakht.PaymentNotFound,
		"2":   pardakht.InvalidCredentials, // the access token or the account
		"3":   pardakht.DuplicateOrder,
		"4":   pardakht.DuplicateOrder,
		"5":   pardakht.RefundNotAllowed,
		"6":   pardakht.RefundExceedsPayment,
		"7":   pardakht.RefundNotAllowed,
		"8":   pardakht.RefundNotAllowed,
		"9":   pardakht.InsufficientBalance,
		"10":  pardakht.AmountOutOfRange,
		"11":  pardakht.InsufficientBalance,
		"14":  pardakht.InvalidCredentials,
		"15":  pardakht.RefundNotAllowed, // at this hour
		"16":  pardakht.RefundNotAllowed,
		"17":  pardakht.AmountOutOfRange,
		"18":  pardakht.RefundFailed,
		"19":  pardakht.UnknownResult,
		"20":  pardakht.RefundFailed,
		"29":  pardakht.InsufficientBalance,
		"500": pardakht.UnknownResult,
	}
)

// Refund gives back all or a part of a payment, from the company's bank account
// that is connected to Zibal. A whole payment is reversed when its bank still
// can, and that is at once.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	body := trackID(payment)
	body["accountId"] = g.AccountID
	body["amount"] = refund.Amount
	body["tryReverse"] = refund.Amount == payment.Amount
	if refund.Reason != "" {
		body["description"] = refund.Reason
	}
	res, err := g.account(ctx, "refund", body, refundCodes)
	if err != nil {
		return refund, err
	}
	refund.Status = pardakht.StatusRefundPending
	if res.True("data", "reversed") {
		refund.Status = pardakht.StatusRefunded
	}
	refund.TrackingCode = ids(res.List("data", "split"))

	return refund, nil
}

// RefundStatus asks where a refund stands. Without a TrackingCode, because its
// answer was lost, it takes the refunds of the payment when they are of this
// amount.
func (g *Gateway) RefundStatus(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	asked := []map[string]any{{"transactionTrackId": trackID(payment)["trackId"]}}
	if refund.TrackingCode != "" {
		asked = nil
		for _, id := range strings.Split(refund.TrackingCode, ",") {
			asked = append(asked, map[string]any{"refundId": id})
		}
	}
	var parts []pardakht.Body
	for _, which := range asked {
		res, err := g.account(ctx, "refund/inquiry", which, accountCodes)
		if err != nil {
			return refund, err
		}
		if res.True("reversed") || res.True("data", "reversed") {
			refund.Status = pardakht.StatusRefunded

			return refund, nil
		}
		list := res.List("data")
		if list == nil {
			return refund, pardakht.Fail(pardakht.UnknownError, "", "the answer has no refunds")
		}
		parts = append(parts, list...)
	}
	if len(parts) == 0 {
		return refund, pardakht.Fail(pardakht.RefundNotFound, "", "")
	}
	var sum int64
	var statuses []pardakht.Status
	for _, part := range parts {
		sum += part.Int("amount")
		status := pardakht.StatusUnknown
		switch part.Text("status") {
		case "0", "1":
			status = pardakht.StatusPending
		case "2":
			status = pardakht.StatusPaid
		case "3":
			status = pardakht.StatusFailed
		}
		statuses = append(statuses, status)
	}
	if refund.TrackingCode == "" && sum != refund.Amount.Rial() {
		return refund, pardakht.Fail(pardakht.UnknownResult, "", "the payment has refunds of another amount")
	}
	status, err := pardakht.Together(statuses...)
	if err != nil {
		return refund, err
	}
	refund.TrackingCode = ids(parts)
	switch status {
	case pardakht.StatusPaid:
		refund.Status = pardakht.StatusRefunded
	case pardakht.StatusPending:
		refund.Status = pardakht.StatusRefundPending
	default:
		refund.Status = status
	}

	return refund, nil
}

func ids(parts []pardakht.Body) string {
	list := make([]string, len(parts))
	for i, part := range parts {
		list[i] = part.Text("refundId")
	}

	return strings.Join(list, ",")
}

func (g *Gateway) account(ctx context.Context, path string, body map[string]any, codes map[string]pardakht.Code) (pardakht.Response, error) {
	if g.AccessToken == "" || g.AccountID == "" {
		return pardakht.Response{}, pardakht.Fail(pardakht.Unsupported, "", "this needs Zibal's AccessToken and AccountID")
	}
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://api.zibal.ir/v1/account/" + path, Client: httpclient.AcceptJSON().Token(g.AccessToken), JSON: body})
	if err != nil {
		return res, err
	}
	// 1 is a success, and in an error it is a payment that Zibal doesn't know.
	if result := res.Text("result"); !res.OK() || result != "1" {
		return res, res.Fail(codes, result, res.Text("message"))
	}

	return res, nil
}
