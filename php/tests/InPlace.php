<?php

namespace Negahi\Pardakht\Tests;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Gateways\Driver;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;

/** A gateway whose payment the application shows in its own page, as laravel-card-to-card does. */
final class InPlace extends Driver
{
    public const REQUIRED = ['enabled'];

    public function info(): Info
    {
        return new Info($this->name, '', Kind::Facilitator);
    }

    public function start(Order $order, Payment $payment): void
    {
        $payment->token = "t-$order->id";
    }

    public function verify(Payment $payment, ?Callback $callback): void {}
}
