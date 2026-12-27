package zarinpal

import (
	"cmp"
	"context"

	"go.laravel.com/httpclient"

	pardakht "github.com/spirket/laravel-pardakht"
)

const (
	findSession = `query Sessions($terminal_id: ID, $reference_id: String) { Session(terminal_id: $terminal_id, reference_id: $reference_id) { id } }`
	addRefund   = `mutation AddRefund($session_id: ID!, $amount: BigInteger!, $description: String, $method: InstantPayoutActionTypeEnum, $reason: RefundReasonEnum) { AddRefund(session_id: $session_id, amount: $amount, description: $description, method: $method, reason: $reason) { id timeline { refund_status } } }`
)

// Refund gives back all or a part of a payment, with the bank's next PAYA
// transfer. It works as in Zarinpal's own SDKs, because its documentation has no
// page about refunds now.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	switch {
	case g.Sandbox:
		return refund, pardakht.Fail(pardakht.Unsupported, "", "Zarinpal's sandbox has no refunds")
	case g.AccessToken == "" || g.TerminalID == "":
		return refund, pardakht.Fail(pardakht.Unsupported, "", "this needs Zarinpal's AccessToken and TerminalID")
	case payment.TrackingCode == "":
		return refund, pardakht.Fail(pardakht.InvalidState, "", "the payment has no TrackingCode, so it was not verified")
	}
	found, err := g.graph(ctx, findSession, map[string]any{"terminal_id": g.TerminalID, "reference_id": payment.TrackingCode})
	if err != nil {
		return refund, err
	}
	sessions := found.List("Session")
	if len(sessions) != 1 {
		return refund, pardakht.Fail(pardakht.PaymentNotFound, "", "the terminal doesn't have one payment with this TrackingCode")
	}
	added, err := g.graph(ctx, addRefund, map[string]any{
		"session_id":  sessions[0].Text("id"),
		"amount":      refund.Amount,
		"description": cmp.Or(refund.Reason, refund.ID),
		"method":      "PAYA",
		"reason":      "CUSTOMER_REQUEST",
	})
	if err != nil {
		return refund, err
	}
	refund.TrackingCode = added.Text("AddRefund", "id")
	// The SDKs name no other status.
	if status := added.Text("AddRefund", "timeline", "refund_status"); status != "PENDING" {
		return refund, pardakht.Fail(pardakht.UnknownResult, status, "look for the refund in Zarinpal's panel")
	}
	refund.Status = pardakht.StatusRefundPending

	return refund, nil
}

// RefundStatus fails, because Zarinpal doesn't say how to ask for it.
func (g *Gateway) RefundStatus(_ context.Context, _ pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	return refund, pardakht.Fail(pardakht.Unsupported, "", "look for the refund in Zarinpal's panel")
}

// graph returns what is under "data".
func (g *Gateway) graph(ctx context.Context, query string, variables map[string]any) (pardakht.Body, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:    "https://next.zarinpal.com/api/v4/graphql/",
		Client: httpclient.AcceptJSON().Token(g.AccessToken),
		JSON:   map[string]any{"query": query, "variables": variables},
	})
	if err != nil {
		return pardakht.Body{}, err
	}
	errs := res.List("errors")
	if res.OK() && len(errs) == 0 {
		return res.At("data"), nil
	}
	var first pardakht.Body
	if len(errs) > 0 {
		first = errs[0]
	}

	return pardakht.Body{}, res.Fail(
		map[string]pardakht.Code{"UNAUTHORIZED": pardakht.InvalidCredentials},
		first.Text("readable_code"),
		cmp.Or(first.Text("fa_message"), first.Text("message")),
	)
}
