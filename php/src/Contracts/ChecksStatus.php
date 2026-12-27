<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;

/** A gateway with status(). */
interface ChecksStatus
{
    /** @throws PaymentException */
    public function status(Payment $payment): void;
}
