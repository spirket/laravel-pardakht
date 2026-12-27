<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;

/**
 * A bank or service that takes payments. It is small on purpose: what only some
 * gateways do is in the interfaces beside it, and an action that a gateway
 * doesn't have fails with Code::Unsupported before anything is sent.
 *
 * A gateway only talks to its bank, and writes what it learns on the payment.
 * Locks, logs, events, and statuses after an error are the same for all.
 */
interface Gateway
{
    public function info(): Info;

    /**
     * Registers the payment, and sets its token and where the customer pays.
     *
     * @throws PaymentException
     */
    public function start(Order $order, Payment $payment): void;

    /**
     * Asks for the money. The callback is null when the customer never came back.
     *
     * @throws PaymentException
     */
    public function verify(Payment $payment, ?Callback $callback): void;
}
