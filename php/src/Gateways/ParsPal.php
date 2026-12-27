<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * ParsPal.
 *
 * @see https://developer.parspal.com
 */
final class ParsPal extends Driver implements ChecksStatus
{
    public const REQUIRED = ['api_key'];

    // The numbers of a failed request and the words of a failed verify.
    private const CODES = [
        '-2' => Code::InvalidCredentials,
        '-1' => Code::InvalidCredentials,
        '1' => Code::AmountOutOfRange,
        '2' => Code::InvalidCallbackUrl,
        '3' => Code::InvalidRequest,
        '4' => Code::InvalidIp,
        '10' => Code::MerchantInactive,
        '11' => Code::MerchantInactive,
        '12' => Code::MerchantInactive,
        '20' => Code::GatewayError,
        '30' => Code::InvalidRequest,
        'UNAUTHORIZED' => Code::InvalidCredentials,
        'INVALID_APIKEY' => Code::InvalidCredentials,
        'INVALID_IP' => Code::InvalidIp,
        'INACTIVE_GATEWAY' => Code::MerchantInactive,
        'BLOCKED_GATEWAY' => Code::MerchantInactive,
        'NOTREADY_GATEWAY' => Code::MerchantInactive,
        'SERVICE_NOT_AVAILABLE' => Code::GatewayError,
        'BAD_REQUEST' => Code::InvalidRequest,
        'INVALID_DATA' => Code::InvalidRequest,
        'INVALID_RECEIPT_NUMBER' => Code::PaymentNotFound,
        'AMOUNT_NOT_MATCH' => Code::AmountMismatch,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'پارس‌پال', Kind::Facilitator);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('request', $order->extra + [
            'amount' => $order->amount->rials,
            'return_url' => $order->callbackUrl,
            'order_id' => $order->id,
            'description' => $order->description,
            'payer' => ['name' => $order->customer->name, 'mobile' => $order->customer->mobile, 'email' => $order->customer->email],
        ]);
        if ($res->text('status') !== 'ACCEPTED') {
            throw self::failed($res);
        }
        $payment->token = $res->text('payment_id');
        $payment->redirectUrl = $res->text('link');
    }

    /** Asks for the money, with the receipt that only the callback has. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('order_id'), $payment->id, 'order_id');
            $status = $callback->get('status');
            if ($status !== '100') {
                throw new PaymentException($status === '99' || $status === '77' ? Code::Canceled : Code::NotPaid, $status);
            }
            $receipt = $callback->get('receipt_number');
            if ($receipt === '') {
                throw new PaymentException(Code::NotPaid, '', 'the callback has no receipt_number');
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $res = $this->send('verify', ['amount' => $payment->amount->rials, 'receipt_number' => $payment->reference]);
        $status = $res->text('status');
        if ($status !== 'SUCCESSFUL' && $status !== 'VERIFIED') {
            throw self::failed($res);
        }
        if ($status === 'SUCCESSFUL' || $res->text('paid_amount') !== '') {
            $payment->took(Money::rial($res->int('paid_amount')));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->reference;
        $payment->alreadyVerified = $status === 'VERIFIED';
    }

    /** A payment that is not verified is pending, whether the customer paid or not. */
    public function status(Payment $payment): void
    {
        $res = $this->send('inquiry', ['payment_id' => $payment->token, 'amount' => $payment->amount->rials]);
        if ($res->text('status') !== 'ACCEPTED') {
            throw self::failed($res);
        }
        $payment->status = $res->true('is_verified') ? Status::Paid : Status::Pending;
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $path, array $body): Response
    {
        $host = ($this->settings['sandbox'] ?? false) ? 'https://sandbox.api.parspal.com' : 'https://api.parspal.com';

        return $this->client->send("$host/v1/payment/$path", $body, headers: ['ApiKey' => $this->setting('api_key')]);
    }

    private static function failed(Response $res): PaymentException
    {
        return $res->failure(self::CODES, $res->text('error_code') ?: $res->text('status'), $res->text('message'));
    }
}
