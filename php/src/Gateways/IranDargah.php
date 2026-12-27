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
 * IranDargah, with the second version of its API.
 *
 * @see https://docs.irandargah.com
 */
final class IranDargah extends Driver implements ChecksStatus
{
    public const REQUIRED = ['token'];

    private const CODES = [
        '-1' => Code::Canceled,
        '-2' => Code::InvalidRequest,
        '-3' => Code::InvalidCallbackUrl,
        '-6' => Code::PaymentNotFound,
        '-8' => Code::InvalidRequest,
        '-9' => Code::InvalidRequest,
        '-10' => Code::AmountOutOfRange,
        '-11' => Code::NotPaid, // another amount, which goes back
        '-12' => Code::NotPaid, // another card
        '-13' => Code::DuplicateOrder,
        '-14' => Code::InvalidState,
        '-19' => Code::PaymentNotFound,
        '-21' => Code::NotPaid,
        '-22' => Code::InProgress,
        '-23' => Code::GatewayError,
        '-30' => Code::NotPaid, // the money went back
        '-31' => Code::UnknownResult,
        '-32' => Code::NotPaid,
        '-33' => Code::InvalidState,
        '-50' => Code::InvalidCredentials,
        '-51' => Code::InvalidCredentials,
        '-52' => Code::InvalidIp,
        '-53' => Code::MerchantInactive,
        '-54' => Code::TooManyRequests,
        '-55' => Code::InvalidCallbackUrl,
        '-56' => Code::AmountOutOfRange,
        '-57' => Code::InvalidRequest,
        '-58' => Code::InvalidRequest,
        '-59' => Code::InvalidCallbackUrl,
        '-60' => Code::InvalidRequest,
        '-61' => Code::InvalidMerchant,
        '-99' => Code::NotAllowed,
        '-102' => Code::NotAllowed,
        '403' => Code::InvalidMerchant,
        '404' => Code::PaymentNotFound,
        '405' => Code::GatewayError,
        '451' => Code::MerchantInactive,
        '452' => Code::MerchantInactive,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'ایران درگاه', Kind::Facilitator, Money::rial(100_000), Money::rial(4_000_000_000));
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('payments', $order->extra + [
            'amount' => $order->amount->rials,
            'order_id' => $order->id,
            'callback_url' => $order->callbackUrl,
            'action' => 'GET', // how the customer comes back
        ] + self::filled(['mobile' => $order->customer->mobile, 'description' => $order->description]), ['Idempotency-Key' => bin2hex(random_bytes(16))]);
        $payment->token = $res->text('data', 'transaction', 'authority');
        $payment->redirectUrl = $res->text('data', 'transaction', 'gateway_url');
    }

    /** A second verify gets the same answer as the first. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('authority'), $payment->token, 'authority');
            $code = $callback->get('status_code');
            if ($code !== '201' && $code !== '100') {
                throw new PaymentException($code === '-1' ? Code::Canceled : Code::NotPaid, $code, $callback->get('message'));
            }
            $payment->card = $callback->get('card_pan');
        }
        $res = $this->send('verifications', ['authority' => $payment->token, 'amount' => $payment->amount->rials, 'order_id' => $payment->id]);
        $payment->took(Money::rial($res->int('data', 'verification', 'amount')));
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('data', 'verification', 'ref_id');
    }

    public function status(Payment $payment): void
    {
        $status = $this->send('payments/'.rawurlencode($payment->token))->text('data', 'transaction', 'status');
        $payment->status = match ($status) {
            'completed' => Status::Paid,
            'pending' => Status::Pending,
            'cancelled' => Status::Canceled,
            'failed', 'timeout' => Status::Failed,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    /**
     * @param  array<string, mixed>|null  $body  nothing to only ask
     * @param  array<string, string>  $headers
     */
    private function send(string $path, ?array $body = null, array $headers = []): Response
    {
        $host = ($this->settings['sandbox'] ?? false) ? 'https://sandbox.irandargah.com' : 'https://ipg.irandargah.com';
        $res = $this->client->send("$host/v2/$path", $body, headers: ['Authorization' => 'Bearer '.$this->setting('token')] + $headers, method: $body === null ? 'GET' : 'POST');
        // A payment that is not finished has no success, and no error.
        if (! $res->true('success') && $res->text('data', 'transaction', 'status') === '') {
            throw $res->failure(self::CODES, $res->text('error', 'code') ?: $res->text('code') ?: $res->text('status_code'), $res->text('error', 'message') ?: $res->text('message'));
        }

        return $res;
    }
}
