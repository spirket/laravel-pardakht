<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Contracts\Settles;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Status;

/**
 * A gateway without a bank, for development and tests. The customer comes
 * straight back, and the payment is paid by the order's payer. The setting "fails" has the Code that
 * every verify fails with instead.
 */
final class Fake extends Driver implements Refunds, Settles
{
    public const REQUIRED = ['enabled'];

    public function info(): Info
    {
        return new Info($this->name, 'درگاه آزمایشی', Kind::Facilitator, payerChecks: [PayerCheck::NationalCode, PayerCheck::Mobile, PayerCheck::Cards]);
    }

    public function start(Order $order, Payment $payment): void
    {
        $payment->token = "fake-$order->id";
        $payment->redirectUrl = $order->callbackUrl;
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        $fails = $this->settings['fails'] ?? null;
        if ($fails instanceof Code) {
            throw new PaymentException($fails);
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = "1$payment->id";
    }

    public function settle(Payment $payment): void
    {
        $payment->status = Status::Paid;
    }

    public function refund(Payment $payment, Refund $refund): void
    {
        $refund->status = Status::Refunded;
        $refund->trackingCode = "2$refund->id";
    }

    public function refundStatus(Payment $payment, Refund $refund): void
    {
        $this->refund($payment, $refund);
    }
}
