<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;

/** A gateway with update(). */
interface Updates
{
    /** @throws PaymentException */
    public function update(Payment $payment, Order $order): void;
}
