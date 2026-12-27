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
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Aqaye Pardakht. The pin "sandbox" pays with no money.
 *
 * @see https://aqayepardakht.ir/api/
 */
final class AqayePardakht extends Driver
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

    public function info(): Info
    {
        return new Info($this->name, 'آقای پرداخت', Kind::Facilitator, Money::toman(1_000), Money::toman(400_000_000), toman: true);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('create', $order->extra + [
            'amount' => $order->amount->tomans(),
            'callback' => $order->callbackUrl,
            'callback_method' => 'GET',
            'invoice_id' => $order->id,
        ] + self::filled(['mobile' => $order->customer->mobile, 'email' => $order->customer->email, 'description' => $order->description]));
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
