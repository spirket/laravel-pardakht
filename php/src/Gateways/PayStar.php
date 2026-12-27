<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Status;

/**
 * PayStar.
 *
 * @see https://docs.paystar.ir/docs/gateway
 */
final class PayStar extends Driver implements ChecksStatus
{
    public const REQUIRED = ['gateway_id', 'sign_key'];

    private const CODES = [
        -1 => Code::InvalidRequest,
        -2 => Code::MerchantInactive,
        -3 => Code::DuplicateOrder,
        -4 => Code::AmountOutOfRange,
        -5 => Code::PaymentNotFound,
        -6 => Code::InvalidState,
        -7 => Code::InvalidRequest,
        -8 => Code::InvalidState,
        -9 => Code::NotPaid,
        -16 => Code::NotAllowed,
        -98 => Code::NotPaid,
        -99 => Code::GatewayError,
        'unauthenticated' => Code::InvalidCredentials,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'پی‌استار', Kind::Facilitator, Money::rial(100_000), Money::rial(500_000_000));
    }

    private function sign(int|string ...$parts): string
    {
        return hash_hmac('sha512', implode('#', $parts), $this->setting('sign_key'));
    }

    public function start(Order $order, Payment $payment): void
    {
        $customer = $order->customer;
        $data = $this->send('create', $order->extra + [
            'amount' => $order->amount->rials,
            'order_id' => $order->id,
            'callback' => $order->callbackUrl,
            'callback_method' => 1, // GET
            'sign' => $this->sign($order->amount->rials, $order->id, $order->callbackUrl),
        ] + self::filled(['name' => $customer->name, 'phone' => $customer->mobile, 'mail' => $customer->email, 'description' => $order->description]));
        $payment->token = $data->text('ref_num');
        $payment->redirectUrl = 'https://core.paystar.ir/api/pardakht/payment?token='.urlencode($data->text('token'));
    }

    /**
     * Works for 10 minutes. It signs the card and the tracking code, which only
     * the callback has, and keeps them in the payment's meta for the next time.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('ref_num'), $payment->token, 'ref_num');
            $status = $callback->get('status');
            if ($status !== '1') {
                throw new PaymentException(self::CODES[$status] ?? Code::NotPaid, $status);
            }
            $payment->meta = ['card_number' => $callback->get('card_number'), 'tracking_code' => $callback->get('tracking_code')];
        } elseif ($this->verified($payment)) {
            return;
        }

        [$card, $tracking] = [$payment->meta['card_number'] ?? '', $payment->meta['tracking_code'] ?? ''];
        try {
            $this->send('verify', [
                'ref_num' => $payment->token,
                'amount' => $payment->amount->rials,
                'sign' => $this->sign($payment->amount->rials, $payment->token, $card, $tracking),
            ]);
        } catch (PaymentException $e) {
            // After -6 an earlier verify arrived.
            if ($e->bankCode === '-6' && $this->verified($payment)) {
                return;
            }

            throw $e;
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $tracking;
        $payment->card = $card;
    }

    /**
     * Whether an earlier verify arrived. False is a payment that can be verified
     * now.
     *
     * @throws PaymentException
     */
    private function verified(Payment $payment): bool
    {
        $data = $this->inquire($payment);
        $status = $data->text('status');
        if ($status === 'SUCCEED') {
            $payment->took(Money::rial($data->int('payment_amount')));
            $payment->status = Status::Paid;
            $payment->alreadyVerified = true;
            $payment->trackingCode = $data->text('tracking_code');
            $payment->card = $data->text('card_number');

            return true;
        }
        if ($status === 'VERIFY_PENDING') {
            if (($payment->meta['tracking_code'] ?? '') === '') {
                throw new PaymentException(Code::InProgress, $status, "PayStar can't verify a payment without its callback");
            }

            return false;
        }

        throw new PaymentException(match ($status) {
            'INIT' => Code::InProgress,
            'CANCELED' => Code::Canceled,
            'UNVERIFIED' => Code::VerifyExpired,
            'FAILED' => Code::NotPaid,
            'REVERSED' => Code::InvalidState,
            default => Code::UnknownError,
        }, $status);
    }

    public function status(Payment $payment): void
    {
        $status = $this->inquire($payment)->text('status');
        $payment->status = match ($status) {
            'SUCCEED' => Status::Paid,
            'INIT', 'VERIFY_PENDING' => Status::Pending,
            'FAILED', 'UNVERIFIED' => Status::Failed,
            'CANCELED' => Status::Canceled,
            'REVERSED' => Status::Reversed,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    private function inquire(Payment $payment): Body
    {
        return $this->send('inquiry', ['ref_num' => $payment->token]);
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Body
    {
        $res = $this->client->send("https://core.paystar.ir/api/pardakht/$method", $body, headers: ['Authorization' => 'Bearer '.$this->setting('gateway_id')]);
        if ($res->text('status') !== '1') {
            throw $res->failure(self::CODES, $res->text('status'), $res->text('message'));
        }

        return $res->at('data');
    }
}
