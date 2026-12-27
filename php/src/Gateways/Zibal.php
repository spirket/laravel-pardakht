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
 * Zibal. The merchant "zibal" pays with no money.
 *
 * @see https://help.zibal.ir/ipg
 */
final class Zibal extends Driver implements ChecksStatus
{
    public const REQUIRED = ['merchant'];

    private const CODES = [
        102 => Code::InvalidMerchant,
        103 => Code::MerchantInactive,
        104 => Code::InvalidMerchant,
        105 => Code::AmountOutOfRange,
        106 => Code::InvalidCallbackUrl,
        107 => Code::InvalidRequest,
        108 => Code::InvalidRequest,
        109 => Code::InvalidRequest,
        110 => Code::InvalidRequest,
        111 => Code::InvalidRequest,
        112 => Code::NotAllowed,
        113 => Code::AmountOutOfRange,
        114 => Code::InvalidRequest,
        115 => Code::InvalidIp,
        116 => Code::InvalidRequest,
        117 => Code::InvalidRequest,
        118 => Code::InvalidRequest,
        140 => Code::InvalidRequest,
        141 => Code::InvalidRequest,
        202 => Code::NotPaid,
        203 => Code::PaymentNotFound,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'زیبال', Kind::Facilitator, Money::rial(1_000), Money::rial(4_000_000_000));
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('request', $order->extra + [
            'amount' => $order->amount->rials,
            'callbackUrl' => $order->callbackUrl,
            'orderId' => $order->id,
        ] + self::filled(['description' => $order->description, 'mobile' => $order->customer->mobile]));
        $payment->token = $res->text('trackId');
        $payment->redirectUrl = "https://gateway.zibal.ir/start/$payment->token";
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback === null) {
            // Verify calls a payment not paid whose customer is still at the
            // bank, so without a callback the status comes first.
            $status = $this->inquire($payment)->text('status');
            if ($status !== '1' && $status !== '2') {
                throw self::why($status);
            }
        } else {
            self::same($callback->get('trackId'), $payment->token, 'trackId');
            if ($callback->get('success') !== '1') {
                $status = $callback->get('status');

                throw $status === '1' || $status === '2' ? new PaymentException(Code::NotPaid, $status) : self::why($status);
            }
        }

        $res = $this->send('verify', ['trackId' => (int) $payment->token]);
        if ($payment->alreadyVerified = $res->text('result') === '201') {
            // The answer to a second verify has no details.
            $res = $this->inquire($payment);
            if ($res->text('status') !== '1') {
                throw new PaymentException(Code::InvalidState, $res->text('status'));
            }
        }
        $payment->took(Money::rial($res->int('amount')));
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('refNumber') ?: $payment->token;
        $payment->card = $res->text('cardNumber');
    }

    /** Why a payment of this status can't be verified. */
    private static function why(string $status): PaymentException
    {
        return new PaymentException(match ($status) {
            '-1' => Code::InProgress,
            '-2', '11' => Code::GatewayError,
            '3' => Code::Canceled,
            '15', '16', '18' => Code::InvalidState,
            default => $status >= 4 && $status <= 21 ? Code::NotPaid : Code::UnknownError,
        }, $status);
    }

    public function status(Payment $payment): void
    {
        $status = $this->inquire($payment)->text('status');
        $payment->status = match ($status) {
            '1' => Status::Paid,
            '2', '-1' => Status::Pending,
            '3' => Status::Canceled,
            '15' => Status::Refunded,
            '16' => Status::RefundPending,
            '18' => Status::Reversed,
            default => self::why($status)->reason === Code::NotPaid ? Status::Failed : throw self::why($status),
        };
    }

    private function inquire(Payment $payment): Response
    {
        return $this->send('inquiry', ['trackId' => (int) $payment->token]);
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Response
    {
        $res = $this->client->send("https://gateway.zibal.ir/v1/$method", $body + ['merchant' => $this->setting('merchant')]);
        $result = $res->text('result');
        if ($result !== '100' && ($method !== 'verify' || $result !== '201')) {
            throw $res->failure(self::CODES, $result, $res->text('message'));
        }

        return $res;
    }
}
