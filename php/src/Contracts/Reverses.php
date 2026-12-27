<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;

/** A gateway with reverse(). */
interface Reverses
{
    /** @throws PaymentException */
    public function reverse(Payment $payment): void;
}
