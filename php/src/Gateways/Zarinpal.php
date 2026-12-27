<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Status;

/**
 * Zarinpal.
 *
 * @see https://www.zarinpal.com/docs/paymentGateway/
 */
final class Zarinpal extends Driver implements ChecksStatus, Reverses
{
    public const REQUIRED = ['merchant_id'];

    private const CODES = [
        -9 => Code::InvalidRequest,
        -10 => Code::InvalidMerchantOrIp,
        -11 => Code::MerchantInactive,
        -12 => Code::TooManyRequests,
        -13 => Code::NotAllowed,
        -14 => Code::InvalidCallbackUrl,
        -15 => Code::MerchantInactive,
        -16 => Code::NotAllowed,
        -17 => Code::NotAllowed,
        -18 => Code::NotAllowed,
        -19 => Code::NotAllowed,
        -40 => Code::InvalidRequest,
        -41 => Code::AmountOutOfRange,
        -50 => Code::AmountMismatch,
        -51 => Code::NotPaid,
        -52 => Code::GatewayError,
        -53 => Code::PaymentNotFound,
        -54 => Code::PaymentNotFound,
        -55 => Code::PaymentNotFound,
        -60 => Code::RefundNotAllowed,
        -61 => Code::InvalidState,
        -62 => Code::InvalidIp,
        -63 => Code::RefundExpired,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'زرین‌پال', Kind::Facilitator, max: Money::toman(100_000_000));
    }

    private function url(string $path): string
    {
        return ($this->settings['sandbox'] ?? false ? 'https://sandbox.zarinpal.com/pg/' : 'https://payment.zarinpal.com/pg/').$path;
    }

    public function start(Order $order, Payment $payment): void
    {
        $data = $this->send('request', $order->extra + [
            'amount' => $order->amount->rials,
            'currency' => 'IRR',
            'description' => $order->description === '' ? $order->id : $order->description,
            'callback_url' => $order->callbackUrl,
            'metadata' => ['order_id' => $order->id] + self::filled(['mobile' => $order->customer->mobile, 'email' => $order->customer->email]),
        ]);
        $payment->token = $data->text('authority');
        $payment->redirectUrl = $this->url("StartPay/$payment->token");
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback === null) {
            // Verify calls a payment failed whose customer is still at the bank,
            // so without a callback the status comes first.
            $status = $this->inquire($payment);
            if ($status === 'FAILED') {
                throw new PaymentException(Code::NotPaid, $status);
            }
            if ($status === 'IN_BANK') {
                throw new PaymentException(Code::InProgress, $status);
            }
        } else {
            self::same($callback->get('Authority'), $payment->token, 'Authority');
            if ($callback->get('Status') !== 'OK') {
                throw new PaymentException(Code::Canceled, $callback->get('Status'));
            }
        }

        $data = $this->send('verify', ['amount' => $payment->amount->rials, 'currency' => 'IRR', 'authority' => $payment->token]);
        $payment->status = Status::Paid;
        $payment->trackingCode = $data->text('ref_id');
        $payment->card = $data->text('card_pan');
        $payment->alreadyVerified = $data->text('code') === '101';
    }

    /** Works for 30 minutes. The server's IP must be set in the Zarinpal panel. */
    public function reverse(Payment $payment): void
    {
        $this->send('reverse', ['authority' => $payment->token]);
        $payment->status = Status::Reversed;
    }

    public function status(Payment $payment): void
    {
        $status = $this->inquire($payment);
        $payment->status = match ($status) {
            'VERIFIED' => Status::Paid,
            'PAID', 'IN_BANK' => Status::Pending,
            'FAILED' => Status::Failed,
            'REVERSED' => Status::Reversed,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    private function inquire(Payment $payment): string
    {
        return $this->send('inquiry', ['authority' => $payment->token])->text('status');
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Body
    {
        $res = $this->client->send($this->url("v4/payment/$method.json"), $body + ['merchant_id' => $this->setting('merchant_id')]);
        $data = $res->at('data');
        if (in_array($data->text('code'), ['100', '101'], true)) {
            return $data;
        }
        // inquiry says "errors": {"authority": ["Invalid authority.", "-54"]}.
        $list = $res->list('errors', 'authority');
        $code = $list === [] ? ($res->text('errors', 'code') ?: $data->text('code')) : end($list)->text();

        throw $res->failure(self::CODES, $code, $res->text('errors', 'message') ?: $res->text('message') ?: $data->text('message'));
    }
}
