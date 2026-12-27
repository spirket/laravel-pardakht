<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Shepa.
 *
 * @see https://shepa.com/doc/rial-gateway/
 */
final class Shepa extends Driver implements Refunds
{
    public const REQUIRED = ['api_key'];

    public function info(): Info
    {
        return new Info($this->name, 'شپا', Kind::Facilitator);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->client->send($this->host().'/api/v1/token', form: $order->extra + self::filled([
            'api' => $this->setting('api_key'),
            'amount' => (string) $order->amount->rials,
            'callback' => $order->callbackUrl,
            'mobile' => $order->customer->mobile,
            'email' => $order->customer->email,
            'description' => $order->description,
        ]));
        $payment->token = self::result($res)->text('token');
        $payment->redirectUrl = $this->host()."/v1/$payment->token";
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('token'), $payment->token, 'token');
            if ($callback->get('status') !== 'success') {
                throw new PaymentException(Code::NotPaid, $callback->get('status'));
            }
        }
        $res = self::result($this->client->send($this->host().'/api/v1/verify', [
            'api' => $this->setting('api_key'),
            'token' => $payment->token,
            'amount' => $payment->amount->rials,
        ]));
        $payment->took(Money::rial($res->int('amount')));
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('refid');
        $payment->reference = $res->text('transaction_id');
        $payment->card = $res->text('card_pan');
    }

    /** From the balance of the refund service, which Shepa turns on. */
    public function refund(Payment $payment, Refund $refund): void
    {
        if ($payment->reference === '') {
            throw new PaymentException(Code::InvalidState, '', 'the payment has no reference, so it was not verified');
        }
        $res = $this->client->send($this->host().'/api/v1/refund-transaction', [
            'api' => $this->setting('api_key'),
            'amount' => $refund->amount->rials,
            'transaction_id' => $payment->reference,
        ]);
        if (! $res->true('success')) {
            throw self::failed($res);
        }
        $refund->status = Status::RefundPending;
        $refund->trackingCode = $res->text('result');
    }

    /** Shepa has no call for it. */
    public function refundStatus(Payment $payment, Refund $refund): void
    {
        throw new PaymentException(Code::Unsupported, '', "look for the refund in Shepa's panel");
    }

    private function host(): string
    {
        return ($this->settings['sandbox'] ?? false) ? 'https://sandbox.shepa.com' : 'https://merchant.shepa.com';
    }

    /** What is under "result". */
    private static function result(Response $res): Body
    {
        if ($res->text('result', 'token') === '' && $res->text('result', 'refid') === '') {
            throw self::failed($res);
        }

        return $res->at('result');
    }

    /** Shepa's errors have no codes. */
    private static function failed(Response $res): PaymentException
    {
        $messages = array_map(static fn (Body $text): string => $text->text(), [...$res->list('error'), ...$res->list('errors')]);

        return $res->failure([], '', $res->text('error') ?: $res->text('message') ?: ($messages[0] ?? ''));
    }
}
