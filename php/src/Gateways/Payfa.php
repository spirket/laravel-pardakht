<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Payfa.
 *
 * This follows the packages that work with it.
 */
final class Payfa extends Driver
{
    public const REQUIRED = ['api_key'];

    public function info(): Info
    {
        return new Info($this->name, 'پی‌فا', Kind::Facilitator);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('Request', $order->extra + [
            'amount' => $order->amount->rials,
            'callbackUrl' => $order->callbackUrl,
            'invoiceId' => $order->id,
        ] + self::filled(['mobileNumber' => $order->customer->mobile]));
        $payment->token = $res->text('paymentId');
        $payment->redirectUrl = "https://payment.payfa.ir/v2/api/Transaction/Pay/$payment->token";
    }

    /**
     * The amount is the one that the payment was registered with, and Payfa
     * doesn't always repeat it.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        self::same($callback === null ? $payment->token : $callback->get('paymentId'), $payment->token, 'paymentId');
        $res = $this->send('Verify/'.rawurlencode($payment->token), []);
        if ($res->text('amount') !== '') {
            $payment->took(Money::rial($res->int('amount')));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('transactionId');
        $payment->card = $res->text('cardNumber');
    }

    /**
     * Payfa's errors have no code but the HTTP status.
     *
     * @param  array<string, mixed>  $body
     */
    private function send(string $path, array $body): Response
    {
        $res = $this->client->send("https://payment.payfa.com/v2/api/Transaction/$path", $body, headers: ['X-API-Key' => $this->setting('api_key')]);
        if ($res->status !== 200 || $res->text('paymentId').$res->text('transactionId') === '') {
            throw $res->failure([], (string) $res->status, $res->text('title') ?: $res->text('message'));
        }

        return $res;
    }
}
