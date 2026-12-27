<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * NovinoPay. The merchant "test" pays with no money.
 *
 * @see https://novinopay.com/docs
 */
final class NovinoPay extends Driver
{
    public const REQUIRED = ['merchant_id'];

    private const CODES = [
        -1 => Code::InvalidRequest,
        -101 => Code::InvalidMerchant,
        -102 => Code::InvalidIp,
        -103 => Code::InvalidCallbackUrl,
        -104 => Code::AmountOutOfRange,
        -105 => Code::AmountOutOfRange,
        -106 => Code::InvalidRequest,
        -107 => Code::InvalidRequest,
        -108 => Code::GatewayError,
        -109 => Code::PaymentNotFound,
        -110 => Code::AmountMismatch,
        -111 => Code::InProgress,
        -112 => Code::NotPaid,
        -113 => Code::VerifyExpired,
        -114 => Code::InvalidState,
        -115 => Code::VerifyExpired,
        -116 => Code::NotPaid,
        -117 => Code::InvalidRequest,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'نوینو', Kind::Facilitator, Money::rial(20_000), Money::rial(4_000_000_000), payerChecks: [PayerCheck::Card]);
    }

    public function start(Order $order, Payment $payment): void
    {
        $customer = $order->customer;
        $res = $this->send('request', self::filled(['card_pan' => $order->payer->card()]) + $order->extra + [
            'amount' => $order->amount->rials,
            'callback_url' => $order->callbackUrl,
            'callback_method' => 'GET',
            'invoice_id' => $order->id,
        ] + self::filled(['description' => $order->description, 'name' => $customer->name, 'mobile' => $order->mobile(), 'email' => $customer->email]));
        $payment->token = $res->text('data', 'authority');
        $payment->redirectUrl = $res->text('data', 'payment_url');
    }

    /** Works for 10 minutes. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('Authority'), $payment->token, 'Authority');
            if ($callback->get('PaymentStatus') !== 'OK') {
                throw new PaymentException(Code::NotPaid, $callback->get('PaymentStatus'));
            }
        }
        $res = $this->send('verification', ['amount' => $payment->amount->rials, 'authority' => $payment->token]);
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('data', 'ref_id');
        $payment->reference = $res->text('data', 'trans_id');
        $payment->card = $res->text('data', 'card_pan');
        $payment->alreadyVerified = $res->text('status') === '101';
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Response
    {
        $res = $this->client->send("https://api.novinopay.com/payment/ipg/v2/$method", $body + ['merchant_id' => $this->setting('merchant_id')]);
        $status = $res->text('status');
        if ($status !== '100' && ($method !== 'verification' || $status !== '101')) {
            throw $res->failure(self::CODES, $status, $res->text('message'));
        }

        return $res;
    }
}
