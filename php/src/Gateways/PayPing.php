<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * PayPing. Reverse needs isReversible in the order's extra.
 *
 * @see https://docs.payping.ir
 */
final class PayPing extends Driver implements ChecksStatus, Reverses
{
    public const REQUIRED = ['token'];

    private const CODES = [
        101 => Code::InvalidRequest,
        102 => Code::MerchantInactive,
        103 => Code::InvalidCredentials,
        104 => Code::AmountOutOfRange,
        105 => Code::InvalidCallbackUrl,
        106 => Code::GatewayError,
        107 => Code::InvalidRequest,
        108 => Code::GatewayError,
        109 => Code::UnknownResult,
        111 => Code::MerchantInactive,
        112 => Code::NotAllowed,
        113 => Code::InvalidRequest,
        114 => Code::GatewayError,
        115 => Code::InvalidState,
        121 => Code::NotPaid,
        122 => Code::PaymentNotFound,
        126 => Code::InvalidState,
        127 => Code::Canceled,
        130 => Code::GatewayError,
        131 => Code::InvalidState,
        132 => Code::InvalidState,
        133 => Code::InvalidRequest,
        134 => Code::RefundNotAllowed,
        135 => Code::RefundExpired,
        137 => Code::AmountMismatch,
        155 => Code::UnknownResult,
        156 => Code::UnknownResult,
        166 => Code::InvalidIp,
        167 => Code::AmountOutOfRange,
        168 => Code::MerchantInactive,
        169 => Code::InvalidRequest,
        170 => Code::VerifyExpired,
        171 => Code::InvalidState,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'پی‌پینگ', Kind::Facilitator, toman: true);
    }

    public function start(Order $order, Payment $payment): void
    {
        $customer = $order->customer;
        $res = $this->send('pay', self::filled(['nationalCode' => $order->payer->nationalCode]) + $order->extra + [
            'amount' => $order->amount->tomans(),
            'returnUrl' => $order->callbackUrl,
            'clientRefId' => $order->id,
        ] + self::filled(['payerIdentity' => $order->mobile() ?: $customer->email, 'payerName' => $customer->name, 'description' => $order->description]));
        if (! $res->ok()) {
            throw self::failure($res);
        }
        $payment->token = $res->text('paymentCode');
        $payment->redirectUrl = $res->text('url');
    }

    /**
     * Works for 10 minutes. It needs the paymentRefId that only the callback has,
     * and keeps it in the payment's meta for the next time.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            $data = Body::parse($callback->get('data'));
            $paid = $callback->get('status') === '1';
            if ($paid || $data->text('paymentCode') !== '') {
                self::same($data->text('paymentCode'), $payment->token, 'paymentCode');
            }
            if (! $paid) {
                $code = $callback->get('errorCode');

                throw new PaymentException(self::CODES[$code] ?? Code::NotPaid, $code);
            }
            $payment->meta = ['payment_ref_id' => $data->text('paymentRefId')];
            $payment->card = $data->text('cardNumber');
        }
        if (($payment->meta['payment_ref_id'] ?? '') === '') {
            throw new PaymentException(Code::InProgress, '', "PayPing can't verify a payment without its callback");
        }

        $res = $this->send('pay/verify', self::reference($payment) + ['amount' => $payment->amount->tomans()]);
        $code = $res->text('metaData', 'code');
        if ($code === '110' || $code === '123') {
            $payment->alreadyVerified = true;
        } elseif ($res->status === 202 || $res->status === 502) {
            // The bank has not answered PayPing yet.
            throw new PaymentException(Code::UnknownResult, $code ?: $res->text('status'), $res->text('title'));
        } elseif (! $res->ok()) {
            throw self::failure($res);
        }
        if (! $payment->alreadyVerified && ! $res->has('amount') && ! $res->has('paymentRefId') && ! $res->has('cardNumber')) {
            throw new PaymentException(Code::UnknownResult, '', 'the answer has nothing of the payment');
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->meta['payment_ref_id'];
        $payment->card = $res->text('cardNumber') ?: $payment->card;
        $payment->cardHash = $res->text('cardHashPan');
    }

    /** Works for 30 minutes. */
    public function reverse(Payment $payment): void
    {
        $res = $this->send('pay/reverse', self::reference($payment));
        if (! $res->ok()) {
            throw self::failure($res);
        }
        $payment->status = Status::Reversed;
    }

    /** PayPing's documentation explains only the status of a paid payment. */
    public function status(Payment $payment): void
    {
        $res = $this->send('report/'.rawurlencode($payment->token));
        if ($res->status === 404) {
            throw new PaymentException(Code::PaymentNotFound, '404');
        }
        if (! $res->ok()) {
            throw self::failure($res);
        }
        $status = $res->text('paymentStatus');
        $payment->status = match (true) {
            $res->text('reverse', 'reversedOn') !== '' => Status::Reversed,
            $status === '25' => Status::Paid,
            default => throw new PaymentException(Code::UnknownError, $status, "PayPing doesn't explain this status"),
        };
    }

    /** @return array<string, mixed> */
    private static function reference(Payment $payment): array
    {
        return ['paymentRefId' => $payment->meta['payment_ref_id'] ?? '', 'paymentCode' => $payment->token];
    }

    private static function failure(Response $res): PaymentException
    {
        $errors = $res->list('metaData', 'errors');

        return $res->failure(self::CODES, $res->text('metaData', 'code'), $errors === [] ? $res->text('title') : $errors[0]->text('message'));
    }

    /** @param  array<string, mixed>|null  $body  nothing to only ask */
    private function send(string $path, ?array $body = null): Response
    {
        return $this->client->send("https://api.payping.ir/v3/$path", $body, headers: ['Authorization' => 'Bearer '.$this->setting('token')], method: $body === null ? 'GET' : 'POST');
    }
}
