<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Item;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Status;
use SensitiveParameter;

/**
 * Azki Vam, which is paid in installments.
 *
 * It gives its documentation only to its shops, so this follows the packages
 * that work with it.
 */
final class Azki extends Driver implements ChecksStatus, Reverses
{
    public const REQUIRED = ['merchant_id', 'key'];

    public const DEFAULTS = ['url' => 'https://api.azkivam.com'];

    private const CODES = [
        '1' => Code::GatewayError,
        '2' => Code::PaymentNotFound,
        '4' => Code::InvalidRequest,
        '5' => Code::PaymentNotFound,
        '15' => Code::NotAllowed,
        '16' => Code::InvalidState,
        '17' => Code::VerifyExpired,
        '18' => Code::InvalidCredentials,
        '19' => Code::InvalidState,
        '20' => Code::CustomerNotEligible,
        '21' => Code::CustomerNotEligible,
        '28' => Code::InvalidState,
        '32' => Code::InvalidRequest,
        '33' => Code::MerchantInactive,
        '34' => Code::MerchantInactive,
        '44' => Code::InvalidRequest,
        '51' => Code::InvalidRequest,
        '59' => Code::InvalidState,
        '60' => Code::InvalidState,
    ];

    // 8 is paid and waits for verify.
    private const STATUSES = [
        '1' => Status::Pending,
        '2' => Status::Paid,
        '3' => Status::Reversed,
        '4' => Status::Failed,
        '5' => Status::Canceled,
        '6' => Status::Paid,
        '7' => Status::Failed,
        '8' => Status::Pending,
        '9' => Status::Paid,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'ازکی‌وام', Kind::PayLater);
    }

    /** The items and the customer's mobile are required. */
    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('/payment/purchase', $order->extra + [
            'amount' => $order->amount->rials,
            'redirect_uri' => $order->callbackUrl,
            'fallback_uri' => $order->callbackUrl,
            'provider_id' => $order->id,
            'mobile_number' => $order->mobile(),
            'merchant_id' => $this->setting('merchant_id'),
            'description' => $order->description,
            'items' => array_map(static fn (Item $item): array => [
                'name' => $item->name,
                'count' => $item->count,
                'amount' => $item->price->rials,
                'url' => '',
            ], $order->items),
        ]);
        $payment->token = $res->text('ticket_id');
        $payment->redirectUrl = $res->text('payment_uri');
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        self::same($callback?->get('ticket_id') ?: $payment->token, $payment->token, 'ticket_id');
        $number = $this->inquire($payment);
        switch (self::STATUSES[$number] ?? null) {
            case Status::Paid:
                $payment->alreadyVerified = true;
                break;
            case Status::Pending:
                if ($number !== '8') {
                    throw new PaymentException(Code::InProgress, $number);
                }
                $this->send('/payment/verify', ['ticket_id' => $payment->token]);
                break;
            case Status::Canceled:
                throw new PaymentException(Code::Canceled, $number);
            case null:
                throw new PaymentException(Code::UnknownError, $number);
            default:
                throw new PaymentException(Code::NotPaid, $number);
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->token;
    }

    public function reverse(Payment $payment): void
    {
        try {
            $this->send('/payment/reverse', ['ticket_id' => $payment->token, 'provider_id' => $payment->id]);
        } catch (PaymentException $e) {
            if ($e->bankCode !== '16') { // a reverse whose first answer was lost
                throw $e;
            }
        }
        $payment->status = Status::Reversed;
    }

    public function status(Payment $payment): void
    {
        $number = $this->inquire($payment);
        $payment->status = self::STATUSES[$number] ?? throw new PaymentException(Code::UnknownError, $number);
    }

    private function inquire(Payment $payment): string
    {
        return $this->send('/payment/status', ['ticket_id' => $payment->token])->text('status');
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $path, array $body): Body
    {
        $res = $this->client->send($this->setting('url').$path, $body, headers: [
            'MerchantId' => $this->setting('merchant_id'),
            'Signature' => self::sign($path, $this->setting('key'), time()),
        ]);
        if ($res->text('rsCode') !== '0') {
            throw $res->failure(self::CODES, $res->text('rsCode'), $res->text('message'));
        }

        return $res->at('result');
    }

    /** Encrypts the path, the time, and the method with the key. */
    private static function sign(string $path, #[SensitiveParameter] string $key, int $now): string
    {
        if (preg_match('/^[0-9a-f]{64}$/i', $key) !== 1) {
            throw new PaymentException(Code::InvalidCredentials, '', 'the key must be 64 hex digits');
        }

        return bin2hex((string) openssl_encrypt("$path#$now#POST#$key", 'aes-256-cbc', (string) hex2bin($key), OPENSSL_RAW_DATA, str_repeat("\0", 16)));
    }
}
