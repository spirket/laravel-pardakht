<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Sepordeh.
 *
 * This follows the packages that work with it.
 */
final class Sepordeh extends Driver
{
    public const REQUIRED = ['merchant_id'];

    private const HOST = 'https://sepordeh.com/merchant/invoices/';

    private const CODES = [
        '400' => Code::InvalidRequest,
        '401' => Code::InvalidCredentials,
        '403' => Code::NotAllowed,
        '404' => Code::PaymentNotFound,
        '500' => Code::GatewayError,
        '503' => Code::GatewayError,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'سپرده', Kind::Facilitator, toman: true);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('add', $order->extra + self::filled([
            'amount' => (string) $order->amount->tomans(),
            'callback' => $order->callbackUrl,
            'orderId' => $order->id,
            'phone' => $order->customer->mobile,
            'description' => $order->description,
        ]));
        $payment->token = $res->text('information', 'invoice_id');
        if ($res->text('status') !== '200' || $payment->token === '') {
            throw self::failed($res);
        }
        $payment->redirectUrl = self::HOST."pay/automatic:true/id:$payment->token";
    }

    /**
     * Asks for the money, with the receipt that only the callback has. The answer
     * has no amount, so its invoice must be the one of this payment.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('orderId'), $payment->id, 'orderId');
            $receipt = $callback->get('authority');
            if ($receipt === '') {
                throw new PaymentException(Code::NotPaid, '', 'the callback has no authority');
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $res = $this->send('verify', ['authority' => $payment->reference]);
        // 101 is a payment that an earlier call verified.
        $status = $res->text('status');
        if ($status !== '200' && $status !== '101') {
            throw self::failed($res);
        }
        if ($res->text('information', 'invoice_id') !== $payment->token) {
            throw new PaymentException(Code::CallbackMismatch, '', 'the receipt is of another invoice');
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->token;
        $payment->card = $res->text('information', 'card');
        $payment->alreadyVerified = $status === '101';
    }

    /** @param  array<string, mixed>  $form */
    private function send(string $path, array $form): Response
    {
        return $this->client->send(self::HOST.$path, form: $form + ['merchant' => $this->setting('merchant_id')]);
    }

    private static function failed(Response $res): PaymentException
    {
        return $res->failure(self::CODES, $res->text('status'), $res->text('message'));
    }
}
