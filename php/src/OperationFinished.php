<?php

namespace Negahi\Pardakht;

/** The event that tells the application's listeners that an operation ended, well or not. */
final class OperationFinished
{
    /** @param  PaymentException|null  $error  null when it went well */
    public function __construct(
        public readonly Operation $operation,
        public readonly Payment $payment,
        public readonly ?Refund $refund,
        public readonly ?PaymentException $error,
        public readonly int $durationMs,
    ) {}
}
