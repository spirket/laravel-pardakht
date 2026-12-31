<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Delivers;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Delivery;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Item;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Digipay: from the wallet and cards, and with credit and buy now, pay later.
 *
 * @see https://www.mydigipay.com/developers/docs/upg/
 */
final class Digipay extends Driver implements Delivers, Refunds
{
    public const REQUIRED = ['client_id', 'client_secret', 'username', 'password'];

    public const DEFAULTS = ['url' => 'https://api.mydigipay.com/digipay/api'];

    /** The type of a purchase whose callback doesn't tell one. */
    private const WALLET = '11';

    private const CODES = [
        1054 => Code::InvalidRequest,
        1103 => Code::NotAllowed,
        1121 => Code::PaymentNotFound,
        6024 => Code::DuplicateOrder,
        6312 => Code::RefundNotAllowed,
        6313 => Code::RefundFailed,
        9000 => Code::PaymentNotFound,
        9001 => Code::InvalidRequest,
        9003 => Code::VerifyExpired,
        9004 => Code::InProgress,
        9005 => Code::InvalidState,
        9006 => Code::GatewayError,
        9007 => Code::NotPaid,
        9008 => Code::DuplicateOrder,
        9009 => Code::VerifyExpired,
        9010 => Code::GatewayError,
        9011 => Code::UnknownResult,
        9012 => Code::InvalidState,
        9022 => Code::RefundExceedsPayment,
        9030 => Code::InvalidRequest,
        9031 => Code::CustomerNotEligible,
        9035 => Code::RefundNotAllowed,
        9036 => Code::CustomerNotEligible,
        10205 => Code::AmountOutOfRange,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'دیجی‌پی', Kind::PayLater);
    }

    /** The customer's mobile number is required. */
    public function start(Order $order, Payment $payment): void
    {
        $basket = $order->items === [] ? [] : ['basketDetailsDto' => [
            'basketId' => substr($order->id, 0, 30),
            'items' => array_map(static fn (Item $item): array => [
                'productCode' => $item->id,
                'brand' => $item->brand,
                'productType' => $item->kind->value + 1,
                'count' => $item->count,
            ], $order->items),
        ]];
        $res = $this->send('POST', 'tickets/business', '11', $order->extra + [
            'amount' => $order->amount->rials,
            'cellNumber' => $order->mobile(),
            'providerId' => $order->id,
            'callbackUrl' => $order->callbackUrl,
        ] + $basket);
        $payment->token = $res->text('ticket');
        $payment->redirectUrl = $res->text('redirectUrl');
    }

    /** Works for 3 minutes. Digipay gives the same answer each time. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            $tracking = $callback->get('trackingCode');
            if ($callback->get('providerId') === '') {
                throw new PaymentException(Code::Canceled);
            }
            self::same($callback->get('providerId'), $payment->id, 'providerId');
            if ($callback->get('result') === 'FAILURE' || $tracking === '') {
                throw new PaymentException(Code::NotPaid, $callback->get('result'));
            }
            if ($callback->get('amount') !== (string) $payment->amount->rials) {
                throw new PaymentException(Code::AmountMismatch, '', 'the callback has another amount');
            }
            $payment->trackingCode = $tracking;
            $payment->meta = ['type' => $callback->get('type') ?: self::WALLET];
        } elseif ($payment->trackingCode === '') {
            // Only the callback has the tracking code. Digipay gives the money
            // back by itself when nobody verifies.
            throw new PaymentException(Code::InProgress, '', 'the customer has not come back');
        }

        $res = $this->send('POST', 'purchases/verify', self::type($payment), ['trackingCode' => $payment->trackingCode, 'providerId' => $payment->id]);
        $payment->took(Money::rial($res->int('amount')));
        $payment->status = Status::Paid;
        $payment->reference = $res->text('rrn');
        $payment->card = $res->text('maskedPan');
    }

    /** Digipay registers it and does it later. */
    public function refund(Payment $payment, Refund $refund): void
    {
        $res = $this->send('POST', 'refunds', self::type($payment), [
            'providerId' => $refund->id,
            'amount' => $refund->amount->rials,
            'saleTrackingCode' => $payment->trackingCode,
        ] + self::filled(['description' => $refund->reason]));
        $refund->status = Status::RefundPending;
        $refund->trackingCode = $res->text('trackingCode');
    }

    public function refundStatus(Payment $payment, Refund $refund): void
    {
        $res = $this->send('GET', 'refunds/'.rawurlencode($refund->id), self::type($payment), codes: [1121 => Code::RefundNotFound] + self::CODES);
        $refund->trackingCode = $res->text('trackingCode') ?: $refund->trackingCode;
        $status = $res->text('status');
        $refund->status = match ($status) {
            '0' => Status::Refunded,
            '1' => Status::Failed,
            '2' => Status::RefundPending,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    /** Credit and buy now, pay later purchases need it. */
    public function deliver(Payment $payment, Delivery $delivery): void
    {
        $this->send('POST', 'purchases/deliver', self::type($payment), [
            'deliveryDate' => (int) $delivery->at->format('Uv'),
            'invoiceNumber' => $delivery->invoice,
            'trackingCode' => $payment->trackingCode,
            'products' => $delivery->products,
        ]);
    }

    private static function type(Payment $payment): string
    {
        return $payment->meta['type'] ?? self::WALLET;
    }

    /**
     * @param  array<string, mixed>|null  $body
     * @param  array<array-key, Code>  $codes
     */
    private function send(string $method, string $path, string $type, ?array $body = null, array $codes = self::CODES): Response
    {
        $url = $this->setting('url');
        $res = $this->client->sendWithToken(
            [$url, $this->setting('client_id'), $this->setting('username')],
            $this->login(...),
            "$url/$path?type=".urlencode($type),
            $body,
            ['Agent' => 'WEB', 'Digipay-Version' => '2022-02-02'],
            $method,
        );
        $code = $res->text('result', 'status');
        if (! $res->ok() || $code !== '0') {
            throw $res->failure($codes, $code, $res->text('result', 'message'));
        }

        return $res;
    }

    /** @return array{string, int} */
    private function login(): array
    {
        $res = $this->client->send(
            $this->setting('url').'/oauth/token',
            form: ['username' => $this->setting('username'), 'password' => $this->setting('password'), 'grant_type' => 'password'],
            headers: ['Authorization' => 'Basic '.base64_encode($this->setting('client_id').':'.$this->setting('client_secret'))],
        );
        $token = $res->text('access_token');
        if (! $res->ok() || $token === '') {
            throw $res->failure(self::CODES, $res->text('result', 'status'), $res->text('result', 'message'));
        }

        return [$token, $res->int('expires_in')];
    }
}
