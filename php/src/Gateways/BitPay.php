<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * BitPay.ir.
 *
 * This follows the packages that work with it.
 */
final class BitPay extends Driver
{
    public const REQUIRED = ['api_key'];

    private const HOST = 'https://bitpay.ir/payment/';

    private const START_CODES = [
        '-1' => Code::InvalidCredentials,
        '-2' => Code::AmountOutOfRange,
        '-3' => Code::InvalidCallbackUrl,
        '-4' => Code::InvalidMerchant,
        '-5' => Code::GatewayError,
    ];

    private const CODES = [
        '-1' => Code::InvalidCredentials,
        '-2' => Code::InvalidRequest,
        '-3' => Code::InvalidRequest,
        '-4' => Code::NotPaid,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'بیت‌پی', Kind::Facilitator, Money::rial(1_000));
    }

    /** The answer is only a number: the payment's, or an error's below zero. */
    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('gateway-send', $order->extra + self::filled([
            'amount' => (string) $order->amount->rials,
            'redirect' => $order->callbackUrl,
            'factorId' => (string) self::number($order->id),
            'name' => $order->customer->name,
            'email' => $order->customer->email,
            'description' => $order->description,
        ]));
        if ($res->int() <= 0) {
            throw $res->failure(self::START_CODES, $res->text(), '');
        }
        $payment->token = $res->text();
        $payment->redirectUrl = self::HOST."gateway-$payment->token-get";
    }

    /** Asks for the money, with the receipt that only the callback has. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('id_get'), $payment->token, 'id_get');
            $receipt = $callback->get('trans_id');
            if ($receipt === '') {
                throw new PaymentException(Code::NotPaid, '', 'the callback has no trans_id');
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $res = $this->send('gateway-result-second', ['id_get' => $payment->token, 'trans_id' => $payment->reference, 'json' => '1']);
        // 11 is a payment that an earlier call verified.
        $code = $res->text('status') ?: $res->text();
        if ($code !== '1' && $code !== '11') {
            throw $res->failure(self::CODES, $code, '');
        }
        if ($code === '1' || $res->text('amount') !== '') {
            $payment->took(Money::rial($res->int('amount')));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->reference;
        $payment->card = $res->text('cardNum');
        $payment->alreadyVerified = $code === '11';
    }

    /** @param  array<string, mixed>  $form */
    private function send(string $path, array $form): Response
    {
        return $this->client->send(self::HOST.$path, form: $form + ['api' => $this->setting('api_key')]);
    }
}
