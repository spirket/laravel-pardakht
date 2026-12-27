<?php

namespace Negahi\Pardakht;

/** Where a payment or a refund stands. It is the same for all gateways. */
enum Status: string
{
    /** Waits for the customer or for verify. */
    case Pending = 'pending';
    /** The money is certain but still needs settle. */
    case Verified = 'verified';
    /** The money needs nothing more. */
    case Paid = 'paid';
    /** The customer left the payment. */
    case Canceled = 'canceled';
    /** The payment or refund did not happen. */
    case Failed = 'failed';
    /** The answer was lost. Ask again, and tell the customer neither yes nor no. */
    case Unknown = 'unknown';
    /** The payment was undone before the bank settled it. */
    case Reversed = 'reversed';
    /** The gateway took the refund but has not done it. */
    case RefundPending = 'refund_pending';
    /** The money went back to the customer. */
    case Refunded = 'refunded';
}
