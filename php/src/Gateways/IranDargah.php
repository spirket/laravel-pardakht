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
use Negahi\Pardakht\Status;

/**
 * IranDargah.
 *
 * This follows the packages that work with it.
 */
final class IranDargah extends Driver
{
    public const REQUIRED = ['merchant_id'];

    private const CODES = [
        '-1' => Code::Canceled,
        '-2' => Code::InvalidRequest,
        '-10' => Code::AmountOutOfRange,
        '-11' => Code::NotPaid, // another amount, which went back
        '-12' => Code::NotPaid, // another card
        '-13' => Code::DuplicateOrder,
        '-20' => Code::PaymentNotFound,
        '-21' => Code::NotPaid,
        '-22' => Code::InProgress,
        '-23' => Code::GatewayError,
        '-30' => Code::NotPaid, // the money went back
        '-31' => Code::GatewayError,
        '201' => Code::InProgress,
        '403' => Code::InvalidMerchant,
        '404' => Code::PaymentNotFound,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'ایران درگاه', Kind::Facilitator, Money::rial(10_000));
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->client->send($this->host().'/payment', form: $order->extra + self::filled([
            'merchantID' => $this->setting('merchant_id'),
            'amount' => (string) $order->amount->rials,
            'callbackURL' => $order->callbackUrl,
            'orderId' => $order->id,
            'mobile' => $order->customer->mobile,
            'description' => $order->description,
        ]));
        if ($res->text('status') !== '200') {
            throw $res->failure(self::CODES, $res->text('status'), $res->text('message'));
        }
        $payment->token = $res->text('authority');
        $payment->redirectUrl = $this->host()."/ird/startpay/$payment->token";
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('authority'), $payment->token, 'authority');
            $code = $callback->get('code');
            if ($code !== '100') {
                throw new PaymentException($code === '-1' ? Code::Canceled : Code::NotPaid, $code, $callback->get('message'));
            }
        }
        $res = $this->client->send($this->host().'/verification', [
            'merchantID' => $this->setting('merchant_id'),
            'authority' => $payment->token,
            'amount' => $payment->amount->rials,
            'orderId' => $payment->id,
        ]);
        // The gateway compares the amount itself. 101 is a payment that an earlier
        // call verified.
        $status = $res->text('status');
        if ($status !== '100' && $status !== '101') {
            throw $res->failure(self::CODES, $status, $res->text('message'));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('refId');
        $payment->card = $res->text('cardNumber');
        $payment->alreadyVerified = $status === '101';
    }

    private function host(): string
    {
        return ($this->settings['sandbox'] ?? false) ? 'https://dargaah.com/sandbox' : 'https://dargaah.com';
    }
}
