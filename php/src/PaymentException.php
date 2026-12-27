<?php

namespace Negahi\Pardakht;

use RuntimeException;
use Throwable;

/** A request that failed. Every action and query throws only it. */
final class PaymentException extends RuntimeException
{
    public string $gateway = '';

    public ?Operation $operation = null;

    /** The payment as it stands now, for you to save. */
    public ?Payment $payment = null;

    /** The refund as it stands now, of refund() and refundStatus(). */
    public ?Refund $refund = null;

    /** The payout as it stands now, of sendPayout(), payoutStatus(), and cancelPayout(). */
    public ?Payout $payout = null;

    /**
     * @param  string  $bankCode  the gateway's own code
     * @param  string  $bankMessage  the gateway's own message
     * @param  Status|null  $status  where the payment, refund, or payout stands now; an inquiry has none
     */
    public function __construct(
        public readonly Code $reason,
        public readonly string $bankCode = '',
        public readonly string $bankMessage = '',
        public ?Status $status = null,
        ?Throwable $previous = null,
    ) {
        parent::__construct(
            "pardakht: $reason->value".($bankCode === '' ? '' : " ($bankCode)").($bankMessage === '' ? '' : ": $bankMessage"),
            0,
            $previous,
        );
    }

    /**
     * What Laravel adds to the log when nobody catches it.
     *
     * @return array<string, mixed>
     */
    public function context(): array
    {
        return ['gateway' => $this->gateway, 'operation' => $this->operation?->value, 'payment_id' => $this->payment?->id, 'payout_id' => $this->payout?->id, 'status' => $this->status?->value];
    }
}
