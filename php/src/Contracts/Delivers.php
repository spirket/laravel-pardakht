<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Delivery;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;

/** A gateway with deliver(). */
interface Delivers
{
    /** @throws PaymentException */
    public function deliver(Payment $payment, Delivery $delivery): void;
}
