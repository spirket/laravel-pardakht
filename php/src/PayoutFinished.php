<?php

namespace Negahi\Pardakht;

/**
 * The event that tells the application's listeners that an operation of a payout
 * ended, well or not. Payouts are not in the package's tables.
 */
final class PayoutFinished
{
    /** @param  PaymentException|null  $error  null when it went well */
    public function __construct(
        public readonly Operation $operation,
        public readonly Payout $payout,
        public readonly ?PaymentException $error,
        public readonly int $durationMs,
    ) {}
}
