<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Refund;

/** A gateway with refund() and refundStatus(). */
interface Refunds
{
    /** @throws PaymentException */
    public function refund(Payment $payment, Refund $refund): void;

    /** @throws PaymentException */
    public function refundStatus(Payment $payment, Refund $refund): void;
}
