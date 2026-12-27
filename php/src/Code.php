<?php

namespace Negahi\Pardakht;

/** Why a request to a gateway failed. It is the same for all gateways. */
enum Code: string
{
    // The shop's settings or account.
    case InvalidIp = 'invalid_ip';
    case InvalidMerchant = 'invalid_merchant';
    /** The gateway has one code for both. */
    case InvalidMerchantOrIp = 'invalid_merchant_or_ip';
    case InvalidCredentials = 'invalid_credentials';
    case MerchantInactive = 'merchant_inactive';
    case NotAllowed = 'not_allowed';
    case InvalidCallbackUrl = 'invalid_callback_url';

    // The request.
    case InvalidRequest = 'invalid_request';
    case AmountOutOfRange = 'amount_out_of_range';
    case DuplicateOrder = 'duplicate_order';
    case TooManyRequests = 'too_many_requests';
    /** The gateway can't do this; nothing was sent. */
    case Unsupported = 'unsupported';

    // The customer and the payment.
    case Canceled = 'canceled';
    case NotPaid = 'not_paid';
    /** The card is not of the order's payer, and the money stays with the customer. */
    case PayerMismatch = 'payer_mismatch';
    case CustomerNotEligible = 'customer_not_eligible';
    case PaymentNotFound = 'payment_not_found';
    /** The callback is of another payment. */
    case CallbackMismatch = 'callback_mismatch';
    case AmountMismatch = 'amount_mismatch';
    case VerifyExpired = 'verify_expired';
    case InvalidState = 'invalid_state';
    case InProgress = 'in_progress';

    // Refunds.
    case RefundNotAllowed = 'refund_not_allowed';
    case RefundExpired = 'refund_expired';
    case RefundExceedsPayment = 'refund_exceeds_payment';
    case RefundNotFound = 'refund_not_found';
    case RefundFailed = 'refund_failed';

    // The company's other services.
    /** It has nothing under this number. */
    case NotFound = 'not_found';
    /** Of the shop's own account there. */
    case InsufficientBalance = 'insufficient_balance';

    // The gateway.
    case GatewayError = 'gateway_error';
    /** Nothing changed there. */
    case GatewayUnreachable = 'gateway_unreachable';
    /** It may have changed something there. */
    case UnknownResult = 'unknown_result';
    /** The gateway's documentation doesn't have the code. */
    case UnknownError = 'unknown_error';

    /** Whether the gateway may have done what it was asked. */
    public function uncertain(): bool
    {
        return in_array($this, [self::UnknownResult, self::GatewayError, self::UnknownError], true);
    }
}
