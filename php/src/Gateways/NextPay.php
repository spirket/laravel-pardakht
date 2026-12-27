<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Inquires;
use Negahi\Pardakht\Contracts\PaysOut;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * NextPay.
 *
 * @see https://nextpay.org/nx/docs
 */
final class NextPay extends Driver implements Inquires, PaysOut, Reverses
{
    use NextPayServices;

    public const REQUIRED = ['api_key'];

    public const SERVICES = [['wid', 'auth'], ['inquiry_api']];

    /** NextPay has no list for its payouts. */
    private const INQUIRY_CODES = [
        400 => Code::InvalidRequest,
        402 => Code::InsufficientBalance,
        403 => Code::InvalidCredentials,
        503 => Code::GatewayError,
    ];

    private const CODES = [
        -1 => Code::InProgress,
        -2 => Code::NotPaid,
        -3 => Code::InProgress,
        -4 => Code::Canceled,
        -20 => Code::InvalidRequest,
        -21 => Code::InvalidRequest,
        -22 => Code::InvalidRequest,
        -23 => Code::InvalidRequest,
        -24 => Code::AmountMismatch,
        -25 => Code::InvalidState,
        -26 => Code::InvalidRequest,
        -27 => Code::InvalidRequest,
        -28 => Code::InvalidRequest,
        -29 => Code::InvalidRequest,
        -30 => Code::AmountOutOfRange,
        -31 => Code::MerchantInactive,
        -32 => Code::InvalidCallbackUrl,
        -33 => Code::InvalidCredentials,
        -34 => Code::PaymentNotFound,
        -35 => Code::InvalidCredentials,
        -37 => Code::PaymentNotFound,
        -38 => Code::PaymentNotFound,
        -39 => Code::InvalidCredentials,
        -40 => Code::MerchantInactive,
        -42 => Code::GatewayError,
        -43 => Code::MerchantInactive,
        -44 => Code::GatewayError,
        -45 => Code::MerchantInactive,
        -46 => Code::InvalidRequest,
        -47 => Code::InvalidCredentials,
        -48 => Code::NotAllowed,
        -49 => Code::InvalidState,
        -50 => Code::InvalidMerchant,
        -51 => Code::InvalidMerchant,
        -52 => Code::MerchantInactive,
        -60 => Code::InvalidRequest,
        -61 => Code::InvalidRequest,
        -62 => Code::InvalidRequest,
        -63 => Code::InvalidRequest,
        -64 => Code::InvalidRequest,
        -65 => Code::InvalidRequest,
        -66 => Code::InvalidRequest,
        -67 => Code::InvalidRequest,
        -68 => Code::InvalidRequest,
        -69 => Code::InvalidRequest,
        -70 => Code::InvalidRequest,
        -71 => Code::InvalidRequest,
        -72 => Code::GatewayError,
        -73 => Code::InvalidCallbackUrl,
        -90 => Code::InvalidState,
        -91 => Code::RefundFailed,
        -92 => Code::RefundFailed,
        -93 => Code::RefundFailed,
        -94 => Code::NotAllowed,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'نکست‌پی', $this->setting('api_key') === '' ? Kind::Services : Kind::Facilitator, payerChecks: [PayerCheck::Card]);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('token', '-1', self::filled(['allowed_card' => $order->payer->card()]) + $order->extra + [
            'order_id' => $order->id,
            'amount' => $order->amount->rials,
            'currency' => 'IRR',
            'callback_uri' => $order->callbackUrl,
        ] + self::filled(['customer_phone' => $order->mobile(), 'payer_name' => $order->customer->name, 'payer_desc' => $order->description]));
        $payment->token = $res->text('trans_id');
        $payment->redirectUrl = "https://nextpay.org/nx/gateway/payment/$payment->token";
    }

    /** Works for 10 minutes. The callback doesn't tell how it went, so NextPay is always asked. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('trans_id'), $payment->token, 'trans_id');
        }
        $res = $this->send('verify', '0', self::transaction($payment));
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('Shaparak_Ref_Id');
        $payment->card = $res->text('card_holder');
    }

    /** Works for 20 minutes after verify. */
    public function reverse(Payment $payment): void
    {
        $this->send('verify', '-90', self::transaction($payment) + ['refund_request' => 'yes_money_back']);
        $payment->status = Status::Reversed;
    }

    /** @return array<string, mixed> */
    private static function transaction(Payment $payment): array
    {
        return ['trans_id' => $payment->token, 'amount' => $payment->amount->rials, 'currency' => 'IRR'];
    }

    /**
     * @param  string  $ok  the code of a good answer, which differs per call
     * @param  array<string, mixed>  $form
     */
    private function send(string $method, string $ok, array $form): Response
    {
        $res = $this->client->send("https://nextpay.org/nx/gateway/$method", form: $form + ['api_key' => $this->setting('api_key')]);
        if ($res->text('code') !== $ok) {
            throw $res->failure(self::CODES, $res->text('code'), $res->text('message'));
        }

        return $res;
    }
}
