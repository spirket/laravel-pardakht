<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Contracts\Settles;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Soap;
use Negahi\Pardakht\Status;

/**
 * Behpardakht Mellat.
 *
 * This follows the packages that work with it.
 */
final class Mellat extends Driver implements ChecksStatus, Reverses, Settles
{
    public const REQUIRED = ['terminal_id', 'username', 'password'];

    private const HOST = 'https://bpm.shaparak.ir/pgwchannel/';

    private const CODES = [
        '17' => Code::Canceled,
        '21' => Code::InvalidMerchant,
        '23' => Code::NotAllowed,
        '24' => Code::InvalidCredentials,
        '25' => Code::AmountOutOfRange,
        '31' => Code::GatewayError,
        '32' => Code::InvalidRequest,
        '34' => Code::GatewayError,
        '35' => Code::InvalidRequest,
        '41' => Code::DuplicateOrder,
        '42' => Code::PaymentNotFound,
        '44' => Code::InvalidState,
        '45' => Code::InvalidState,
        '46' => Code::InvalidState,
        '47' => Code::PaymentNotFound,
        '48' => Code::NotPaid, // it was reversed
        '51' => Code::DuplicateOrder,
        '54' => Code::PaymentNotFound,
        '55' => Code::PaymentNotFound,
        '61' => Code::GatewayError,
        '62' => Code::InvalidCallbackUrl,
        '415' => Code::NotPaid, // the customer's time ended
        '416' => Code::GatewayError,
        '417' => Code::InvalidRequest,
        '418' => Code::InvalidMerchant,
        '421' => Code::InvalidIp,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'به‌پرداخت ملت', Kind::Bank);
    }

    /** $extra can have the "payerId". */
    public function start(Order $order, Payment $payment): void
    {
        [$code, $token] = $this->call('bpPayRequest', $order->id, [
            'amount' => (string) $order->amount->rials,
            'localDate' => self::tehran('Ymd'),
            'localTime' => self::tehran('His'),
            'additionalData' => $order->description,
            'callBackUrl' => $order->callbackUrl,
            'payerId' => (string) ($order->extra['payerId'] ?? '0'),
        ]);
        self::check($code);
        $payment->token = $token;
        $payment->redirectUrl = self::HOST.'startpay.mellat';
        $payment->redirectFields = self::filled(['RefId' => $token, 'MobileNo' => $order->customer->mobile]);
    }

    /** Without settle after it, the money goes back. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('RefId'), $payment->token, 'RefId');
            $code = $callback->get('ResCode');
            if ($code !== '0') {
                throw new PaymentException($code === '17' ? Code::Canceled : Code::NotPaid, $code);
            }
            self::same($callback->get('SaleOrderId'), (string) self::number($payment->id), 'SaleOrderId');
            $receipt = $callback->get('SaleReferenceId');
            if ($receipt === '') {
                throw new PaymentException(Code::NotPaid, '', 'the callback has no SaleReferenceId');
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
            $payment->card = $callback->get('CardHolderPan');
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $code = $this->sale('bpVerifyRequest', $payment);
        self::check($code, '43', '45');
        $payment->status = $code === '45' ? Status::Paid : Status::Verified;
        $payment->alreadyVerified = $code !== '0';
        $payment->trackingCode = $payment->reference;
    }

    /** Calling it again is no error. */
    public function settle(Payment $payment): void
    {
        self::check($this->sale('bpSettleRequest', $payment), '45');
        $payment->status = Status::Paid;
    }

    /** Works before the payment is settled. */
    public function reverse(Payment $payment): void
    {
        self::check($this->sale('bpReversalRequest', $payment), '48');
        $payment->status = Status::Reversed;
    }

    /** Mellat finds the payment by the receipt, which only the callback has. */
    public function status(Payment $payment): void
    {
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $code = $this->sale('bpInquiryRequest', $payment);
        self::check($code, '43', '44', '45', '46', '48');
        $payment->status = match ($code) {
            '44' => Status::Pending, // not verified
            '45' => Status::Paid,
            '48' => Status::Reversed,
            default => Status::Verified, // and not settled
        };
    }

    /** @param  string  $done  the codes of what an earlier call did */
    private static function check(string $code, string ...$done): void
    {
        if ($code !== '0' && ! in_array($code, $done, true)) {
            throw new PaymentException(self::CODES[$code] ?? Code::UnknownError, $code);
        }
    }

    private function sale(string $method, Payment $payment): string
    {
        return $this->call($method, $payment->id, ['saleOrderId' => (string) self::number($payment->id), 'saleReferenceId' => $payment->reference])[0];
    }

    /**
     * @param  array<string, string>  $fields
     * @return array{string, string} the two parts of the answer, such as "0,AF82041a2Bf68989c7ff9"
     */
    private function call(string $method, string $id, array $fields): array
    {
        $res = $this->client->send(self::HOST.'services/pgw', soap: new Soap('http://interfaces.core.sw.bps.com/', $method, [
            'terminalId' => $this->setting('terminal_id'),
            'userName' => $this->setting('username'),
            'userPassword' => $this->setting('password'),
            'orderId' => (string) self::number($id),
        ] + $fields));
        [$code, $token] = explode(',', $res->text('return')) + ['', ''];
        if ($code === '') {
            throw new PaymentException(Code::GatewayError, '', $res->text('faultstring'));
        }

        return [$code, $token];
    }
}
