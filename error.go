package pardakht

import (
	"errors"
	"fmt"
)

// Code is why a request to a gateway failed. It is the same for all gateways.
type Code string

// The codes that every gateway's own codes become.
const (
	// The shop's settings or account.
	InvalidIP           Code = "invalid_ip"
	InvalidMerchant     Code = "invalid_merchant"
	InvalidMerchantOrIP Code = "invalid_merchant_or_ip" // the gateway has one code for both
	InvalidCredentials  Code = "invalid_credentials"
	MerchantInactive    Code = "merchant_inactive"
	NotAllowed          Code = "not_allowed"
	InvalidCallbackURL  Code = "invalid_callback_url"

	// The request.
	InvalidRequest   Code = "invalid_request"
	AmountOutOfRange Code = "amount_out_of_range"
	DuplicateOrder   Code = "duplicate_order"
	TooManyRequests  Code = "too_many_requests"
	Unsupported      Code = "unsupported" // the gateway can't do this; nothing was sent

	// The customer and the payment.
	Canceled            Code = "canceled"
	NotPaid             Code = "not_paid"
	PayerMismatch       Code = "payer_mismatch" // the card is not of the order's payer, and the money stays with the customer
	CustomerNotEligible Code = "customer_not_eligible"
	PaymentNotFound     Code = "payment_not_found"
	CallbackMismatch    Code = "callback_mismatch" // the callback is of another payment
	AmountMismatch      Code = "amount_mismatch"
	VerifyExpired       Code = "verify_expired"
	InvalidState        Code = "invalid_state"
	InProgress          Code = "in_progress"

	// Refunds.
	RefundNotAllowed     Code = "refund_not_allowed"
	RefundExpired        Code = "refund_expired"
	RefundExceedsPayment Code = "refund_exceeds_payment"
	RefundNotFound       Code = "refund_not_found"
	RefundFailed         Code = "refund_failed"

	// The company's other services.
	NotFound            Code = "not_found"            // it has nothing under this number
	InsufficientBalance Code = "insufficient_balance" // the shop's own account there

	// The gateway.
	GatewayError       Code = "gateway_error"
	GatewayUnreachable Code = "gateway_unreachable" // nothing changed there
	UnknownResult      Code = "unknown_result"      // it may have changed something there
	UnknownError       Code = "unknown_error"       // its documentation doesn't have the code
)

// Error is a request that failed. Every action and query returns it.
type Error struct {
	Code      Code
	Gateway   string
	Operation Operation
	// Status is where the payment, refund, or payout stands now. An inquiry has
	// none.
	Status Status
	// BankCode and BankMessage are the gateway's own words.
	BankCode    string
	BankMessage string
	// Err is the cause when there is one, such as a lost connection.
	Err error
}

// Fail returns the error that a [Gateway] gives for its own code and message.
// The action adds the rest.
func Fail(code Code, bankCode, bankMessage string) *Error {
	return &Error{Code: code, BankCode: bankCode, BankMessage: bankMessage}
}

// CodeOf returns the code of err, or an empty one when err is not an [Error].
func CodeOf(err error) Code {
	if e, ok := errors.AsType[*Error](err); ok {
		return e.Code
	}

	return ""
}

func (e *Error) Error() string {
	text := fmt.Sprintf("pardakht: %s: %s: %s", e.Gateway, e.Operation, e.Code)
	if e.BankCode != "" {
		text += fmt.Sprintf(" (%s)", e.BankCode)
	}
	if e.BankMessage != "" {
		text += ": " + e.BankMessage
	}
	if e.Err != nil {
		text += ": " + e.Err.Error()
	}

	return text
}

func (e *Error) Unwrap() error { return e.Err }

// uncertain reports whether the gateway may have done what it was asked.
func (e *Error) uncertain() bool {
	return e.Code == UnknownResult || e.Code == GatewayError || e.Code == UnknownError
}

// paymentStatus returns where a payment stands after e.
func (e *Error) paymentStatus(now Status) Status {
	switch {
	case e.Operation == OpStart:
		return StatusFailed
	case e.Operation == OpVerify && e.Code == Canceled:
		return StatusCanceled
	case e.Operation == OpVerify && (e.Code == NotPaid || e.Code == VerifyExpired || e.Code == AmountMismatch || e.Code == PayerMismatch):
		return StatusFailed
	case e.uncertain() && (e.Operation == OpVerify || e.Operation == OpSettle || e.Operation == OpReverse):
		return StatusUnknown
	}

	return now
}

// refundStatus returns where a refund stands after e.
func (e *Error) refundStatus(now Status) Status {
	switch {
	case e.Operation == OpRefund && (e.uncertain() || e.Code == DuplicateOrder):
		return StatusUnknown
	case e.Operation == OpRefund && e.Code != InProgress, e.Code == RefundNotFound:
		return StatusFailed
	}

	return now
}

// payoutStatus returns where a payout stands after e.
func (e *Error) payoutStatus(now Status) Status {
	switch {
	case e.uncertain() && e.Operation != OpPayoutStatus, e.Operation == OpPayout && e.Code == DuplicateOrder:
		return StatusUnknown
	case e.Operation == OpPayout && e.Code != InProgress, e.Operation == OpPayoutStatus && e.Code == NotFound:
		return StatusFailed
	}

	return now
}
