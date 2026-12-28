<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Contracts\Settles;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Asan Pardakht (AP).
 *
 * @see https://asanpardakht.ir/technical-documents
 */
final class AsanPardakht extends Driver implements Reverses, Settles
{
    public const REQUIRED = ['username', 'password', 'merchant_config_id'];

    // The codes are HTTP statuses, and each call has its own.
    private const START_CODES = [
        '400' => Code::InvalidRequest,
        '401' => Code::InvalidCredentials,
        '412' => Code::GatewayError,
        '449' => Code::GatewayError,
        '469' => Code::InvalidRequest,
        '470' => Code::InvalidRequest,
        '471' => Code::NotAllowed,
        '473' => Code::InvalidCredentials,
        '474' => Code::InvalidIp,
        '475' => Code::InvalidRequest,
        '476' => Code::InvalidRequest,
        '477' => Code::InvalidRequest,
        '478' => Code::InvalidRequest,
        '479' => Code::InvalidRequest,
        '480' => Code::InvalidRequest,
        '481' => Code::InvalidRequest,
        '482' => Code::InvalidRequest,
        '483' => Code::InvalidRequest,
        '484' => Code::GatewayError,
        '485' => Code::InvalidRequest,
        '486' => Code::AmountOutOfRange,
        '487' => Code::NotAllowed,
        '488' => Code::InvalidCallbackUrl,
        '489' => Code::DuplicateOrder,
        '490' => Code::MerchantInactive,
        '491' => Code::InvalidRequest,
        '492' => Code::InvalidRequest,
        '494' => Code::InvalidRequest,
        '495' => Code::InvalidRequest,
        '571' => Code::InvalidMerchant,
        '577' => Code::MerchantInactive,
    ];

    private const RESULT_CODES = [
        '401' => Code::InvalidCredentials,
        '471' => Code::InvalidMerchantOrIp,
        '472' => Code::NotPaid,
        '571' => Code::GatewayError,
    ];

    // Of Verify, Settlement, Cancel, and Reverse. What 473 to 476 mean is in each
    // call.
    private const CODES = [
        '400' => Code::InvalidRequest,
        '401' => Code::InvalidCredentials,
        '471' => Code::NotPaid,
        '472' => Code::InvalidState,
        '473' => Code::InvalidState,
        '474' => Code::InvalidState,
        '475' => Code::InvalidState,
        '476' => Code::InvalidState,
        '477' => Code::InvalidMerchantOrIp,
        '478' => Code::InvalidState,
        '572' => Code::PaymentNotFound,
        '573' => Code::GatewayError,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'آسان پرداخت', Kind::Bank);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('POST', 'Token', $order->extra + [
            'serviceTypeId' => 1,
            'merchantConfigurationId' => $this->setting('merchant_config_id'),
            'localInvoiceId' => self::number($order->id),
            'amountInRials' => $order->amount->rials,
            'localDate' => self::tehran('Ymd His'),
            'callbackURL' => $order->callbackUrl,
            'additionalData' => $order->description,
            'paymentId' => '0',
        ]);
        $this->check($res, self::START_CODES);
        $payment->token = $res->text();
        $payment->redirectUrl = 'https://asan.shaparak.ir';
        $payment->redirectFields = self::filled(['RefId' => $payment->token, 'mobileap' => $order->mobile()]);
    }

    /**
     * Asks what the customer paid, and then for the money. The callback tells
     * nothing that the gateway doesn't. Without settle after it, the money goes
     * back.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        $res = $this->send('GET', 'TranResult?merchantConfigurationId='.urlencode($this->setting('merchant_config_id')).'&localInvoiceId='.self::number($payment->id));
        if ($res->status === 472 && $callback === null) {
            throw new PaymentException(Code::InProgress, '472', $res->text());
        }
        $this->check($res, self::RESULT_CODES);
        if (! $res->has('amount')) {
            throw new PaymentException(Code::UnknownError, '', 'the answer has no amount');
        }
        self::sameAmount($res->int('amount'), $payment);
        $payment->reference = $res->text('payGateTranID');
        $payment->trackingCode = $res->text('rrn');
        $payment->card = $res->text('cardNumber');

        $status = $this->act('Verify', $payment, done: [472, 473, 475], reversed: [474, 476, 478]);
        $payment->status = $status === 473 || $status === 475 ? Status::Paid : Status::Verified;
        $payment->alreadyVerified = $status !== 200;
    }

    /** Works for 3 hours. Calling it again is no error. */
    public function settle(Payment $payment): void
    {
        $this->act('Settlement', $payment, done: [474, 476], reversed: [473, 475]);
        $payment->status = Status::Paid;
    }

    /** Works before the payment is settled. A verified payment has another call than the others. */
    public function reverse(Payment $payment): void
    {
        if ($this->act('Cancel', $payment, done: [472, 474, 476, 479]) === 472) {
            $this->act('Reverse', $payment, done: [473, 475]);
        }
        $payment->status = Status::Reversed;
    }

    /**
     * @param  list<int>  $done  the statuses of what an earlier call did
     * @param  list<int>  $reversed  the statuses of a payment that goes back
     */
    private function act(string $path, Payment $payment, array $done, array $reversed = []): int
    {
        $res = $this->send('POST', $path, [
            'merchantConfigurationId' => $this->setting('merchant_config_id'),
            'payGateTranId' => (int) $payment->reference,
        ]);
        if (! in_array($res->status, $done, true)) {
            $this->check($res, array_fill_keys($reversed, Code::NotPaid) + self::CODES);
        }

        return $res->status;
    }

    /** @param  array<array-key, Code>  $codes  what the HTTP statuses of this call mean */
    private function check(Response $res, array $codes): void
    {
        if (! $res->ok()) {
            throw $res->failure($codes, (string) $res->status, $res->text('message') ?: $res->text());
        }
    }

    /** @param  array<string, mixed>|null  $body */
    private function send(string $method, string $path, ?array $body = null): Response
    {
        return $this->client->send("https://ipgrest.asanpardakht.ir/v1/$path", $body, headers: ['usr' => $this->setting('username'), 'pwd' => $this->setting('password')], method: $method);
    }
}
