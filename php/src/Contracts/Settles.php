<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;

/** A gateway whose verified payments need settle(). */
interface Settles
{
    /** @throws PaymentException */
    public function settle(Payment $payment): void;
}
