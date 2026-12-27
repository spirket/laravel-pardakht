<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\PaysOut;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Aqaye Pardakht. The pin "sandbox" pays with no money.
 *
 * @see https://aqayepardakht.ir/api/
 */
final class AqayePardakht extends Driver implements ChecksStatus, PaysOut
{
    public const REQUIRED = ['pin'];

    private const CODES = [
        -1 => Code::InvalidRequest,
        -2 => Code::InvalidRequest,
        -3 => Code::InvalidRequest,
        -4 => Code::InvalidRequest,
        -5 => Code::AmountOutOfRange,
        -6 => Code::InvalidMerchant,
        -7 => Code::InvalidRequest,
        -8 => Code::PaymentNotFound,
        -9 => Code::PaymentNotFound,
        -10 => Code::AmountMismatch,
        -11 => Code::MerchantInactive,
        -12 => Code::NotAllowed,
        -13 => Code::InvalidRequest,
        -14 => Code::NotAllowed,
        -15 => Code::InvalidCallbackUrl,
        -16 => Code::InvalidCallbackUrl,
        -17 => Code::InvalidRequest,
        '0' => Code::NotPaid,
    ];

    // Each service of the account has its own meaning for a code.
    private const STATUS_CODES = [
        -1 => Code::InvalidRequest,
        -2 => Code::InvalidRequest,
        -3 => Code::InvalidRequest,
        -4 => Code::InvalidCredentials,
        -5 => Code::MerchantInactive,
        -6 => Code::PaymentNotFound,
        -7 => Code::InvalidCredentials,
        '0' => Code::InProgress, // not paid, and the customer may still be at the bank
    ];

    private const BALANCE_CODES = [
        -1 => Code::InvalidRequest,
        -2 => Code::InvalidRequest,
        -3 => Code::InvalidCredentials,
        -4 => Code::MerchantInactive,
        -5 => Code::InvalidCredentials,
    ];

    /** -8 is not here, because the documentation gives it two meanings. */
    private const PAYOUT_CODES = [
        -1 => Code::InvalidRequest,
        -2 => Code::InvalidRequest,
        -3 => Code::InvalidCredentials,
        -4 => Code::InvalidCredentials,
        -5 => Code::InvalidRequest,
        -6 => Code::InvalidRequest,
        -7 => Code::InvalidRequest,
        -9 => Code::InvalidRequest,
        -10 => Code::InvalidRequest,
        -11 => Code::InsufficientBalance,
        -12 => Code::InsufficientBalance,
        -13 => Code::InvalidRequest,
        -14 => Code::InvalidMerchant,
        -15 => Code::InvalidMerchant,
        -16 => Code::NotAllowed,
        -17 => Code::NotAllowed,
        -18 => Code::GatewayError,
        -19 => Code::NotFound,
        -20 => Code::MerchantInactive,
        -21 => Code::AmountOutOfRange,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'آقای پرداخت', Kind::Facilitator, Money::toman(1_000), Money::toman(400_000_000), toman: true, payerChecks: [PayerCheck::Card]);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('create', self::filled(['card_number' => $order->payer->card()]) + $order->extra + [
            'amount' => $order->amount->tomans(),
            'callback' => $order->callbackUrl,
            'callback_method' => 'GET',
            'invoice_id' => $order->id,
        ] + self::filled(['mobile' => $order->mobile(), 'email' => $order->customer->email, 'description' => $order->description]));
        $payment->token = $res->text('transid');
        $payment->redirectUrl = 'https://panel.aqayepardakht.ir/startpay/'.($this->setting('pin') === 'sandbox' ? 'sandbox/' : '').$payment->token;
    }

    /** Its answer has no details, so the tracking code and the card are what the callback says. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('transid'), $payment->token, 'transid');
            if ($callback->get('status') !== '1') {
                throw new PaymentException(Code::NotPaid, $callback->get('status'));
            }
            $payment->trackingCode = $callback->get('tracking_number');
            $payment->card = $callback->get('cardnumber');
        }
        try {
            $this->send('verify', ['amount' => $payment->amount->tomans(), 'transid' => $payment->token]);
        } catch (PaymentException $e) {
            if ($callback === null && $e->reason === Code::NotPaid) {
                // The customer may still be at the bank.
                throw new PaymentException(Code::InProgress, '0');
            }
            if ($e->bankCode !== '2') {
                throw $e;
            }
            $payment->alreadyVerified = true;
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->trackingCode ?: $payment->token;
    }

    /**
     * Aqaye Pardakht doesn't tell whether the payment was verified, so one that
     * isn't paid here stays pending until verify.
     */
    public function status(Payment $payment): void
    {
        $res = $this->service('transinquiry', self::STATUS_CODES, ['transid' => $payment->token]);
        if ($res->text('code') !== '1') {
            throw $res->failure(self::STATUS_CODES, $res->text('code'), '');
        }
        if ($payment->status !== Status::Paid) {
            $payment->status = Status::Pending;
        }
    }

    /** Only to an IBAN that is registered in the panel. Aqaye Pardakht doesn't take the application's id. */
    public function sendPayout(Payout $payout): void
    {
        if ($payout->amount->rials % 10 !== 0) {
            throw new PaymentException(Code::AmountOutOfRange, '', 'Aqaye Pardakht takes only whole tomans');
        }
        $body = $payout->extra + ['amount' => $payout->amount->tomans(), 'iban' => $payout->iban];
        try {
            $res = $this->service('withdraw/request', self::PAYOUT_CODES, $body + ['pin' => $this->setting('pin')]);
        } catch (PaymentException $e) {
            if ($e->bankCode !== '-13') {
                throw $e;
            }
            // Some accounts must not send the pin.
            $res = $this->service('withdraw/request', self::PAYOUT_CODES, $body);
        }
        self::withdrawn($payout, $res);
    }

    /**
     * When the answer of sendPayout() was lost there is nothing to ask with, and a
     * person must look in the panel.
     */
    public function payoutStatus(Payout $payout): void
    {
        if ($payout->trackingCode === '') {
            throw new PaymentException(Code::UnknownResult, '', "look for the payout in Aqaye Pardakht's panel");
        }
        self::withdrawn($payout, $this->service('withdraw/details', self::PAYOUT_CODES, ['id' => $payout->trackingCode]));
    }

    private static function withdrawn(Payout $payout, Response $res): void
    {
        $parts = [];
        foreach ($res->list('data') as $part) {
            $parts[] = match ($part->text('status')) {
                '0' => Status::Pending,
                '1' => Status::Paid,
                '2' => Status::Canceled,
                default => Status::Unknown, // 3 is blocked, which doesn't tell where the money is
            };
            $payout->trackingCode = $part->text('id') ?: $payout->trackingCode;
            $payout->reference = $part->text('tracking_number') ?: $payout->reference;
        }
        $payout->status = self::together($parts);
    }

    /** The money in the account. */
    public function balance(): Money
    {
        return Money::toman($this->service('getmoney', self::BALANCE_CODES, [])->int('money'));
    }

    /**
     * A request of the account, which has a secret of its own.
     *
     * @param  array<array-key, Code>  $codes
     * @param  array<string, mixed>  $body
     */
    private function service(string $path, array $codes, array $body): Response
    {
        [$account, $code] = [$this->setting('account'), $this->setting('code')];
        if ($account === '' || $code === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs Aqaye Pardakht's account and code");
        }
        $res = $this->client->send("https://panel.aqayepardakht.ir/api/v2/$path", ['account' => $account, 'code' => $code] + $body);
        if ($res->text('status') !== 'success') {
            throw $res->failure($codes, $res->text('code'), $res->text('message'));
        }

        return $res;
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Response
    {
        $res = $this->client->send("https://panel.aqayepardakht.ir/api/v2/$method", $body + ['pin' => $this->setting('pin')]);
        $code = $res->text('code');
        if ($res->text('status') !== 'success' || ($method === 'verify' && $code !== '1')) {
            throw $res->failure(self::CODES, $code, $res->text('message'));
        }

        return $res;
    }
}
