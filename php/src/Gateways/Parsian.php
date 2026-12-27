<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Soap;
use Negahi\Pardakht\Status;

/**
 * Parsian (PEC).
 *
 * This follows the packages that work with it.
 */
final class Parsian extends Driver implements Reverses
{
    public const REQUIRED = ['pin'];

    private const CODES = [
        '-1552' => Code::NotAllowed,
        '-1550' => Code::InvalidState,
        '-1549' => Code::InvalidState,
        '-1531' => Code::NotPaid,
        '-1530' => Code::NotAllowed,
        '-1528' => Code::PaymentNotFound,
        '-1000' => Code::GatewayError,
        '-138' => Code::Canceled,
        '-132' => Code::AmountOutOfRange,
        '-131' => Code::PaymentNotFound,
        '-130' => Code::VerifyExpired,
        '-128' => Code::InvalidIp,
        '-127' => Code::InvalidCallbackUrl,
        '-126' => Code::InvalidMerchant,
        '-121' => Code::InvalidRequest,
        '-120' => Code::InvalidRequest,
        '-118' => Code::InvalidRequest,
        '-117' => Code::InvalidRequest,
        '-116' => Code::InvalidRequest,
        '-113' => Code::InvalidRequest,
        '-112' => Code::DuplicateOrder,
        '-111' => Code::AmountOutOfRange,
        '-108' => Code::NotAllowed,
        '-107' => Code::NotAllowed,
        '-103' => Code::NotAllowed,
        '-102' => Code::NotPaid, // it was reversed
        '-101' => Code::InvalidMerchantOrIp,
        '-100' => Code::MerchantInactive,
        '-1' => Code::GatewayError,
        '3' => Code::InvalidMerchant,
        '58' => Code::NotAllowed,
        '61' => Code::AmountOutOfRange,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'پارسیان', Kind::Bank);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->call('Sale', 'SalePaymentRequest', [
            'Amount' => (string) $order->amount->rials,
            'OrderId' => (string) self::number($order->id),
            'CallBackUrl' => $order->callbackUrl,
            'AdditionalData' => $order->description,
            'Originator' => $order->customer->mobile,
        ]);
        if ($res->text('Status') !== '0' || $res->int('Token') === 0) {
            throw self::failed($res);
        }
        $payment->token = $res->text('Token');
        $payment->redirectUrl = 'https://pec.shaparak.ir/NewIPG/?Token='.urlencode($payment->token);
    }

    /** Parsian's answer has no amount: it is the one that the token was made for. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('Token'), $payment->token, 'Token');
            $status = $callback->get('status');
            if ($status !== '0') {
                throw new PaymentException($status === '-138' ? Code::Canceled : Code::NotPaid, $status);
            }
        }
        $res = $this->call('Confirm', 'ConfirmPayment', ['Token' => $payment->token]);
        $status = $res->text('Status');
        if ($status === '-1531' && $callback === null) {
            throw new PaymentException(Code::InProgress, $status, $res->text('Message'));
        }
        $payment->alreadyVerified = $status === '-1533' || $status === '2';
        if (! $payment->alreadyVerified && ($status !== '0' || $res->int('RRN') <= 0)) {
            throw self::failed($res);
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('RRN') ?: ($callback?->get('RRN') ?? '');
        $payment->card = $res->text('CardNumberMasked');
    }

    public function reverse(Payment $payment): void
    {
        $res = $this->call('Reversal', 'ReversalRequest', ['Token' => $payment->token]);
        // -1551 is a reverse whose first answer was lost.
        if (! in_array($res->text('Status'), ['0', '-1551'], true)) {
            throw self::failed($res);
        }
        $payment->status = Status::Reversed;
    }

    /** @param  array<string, string>  $fields */
    private function call(string $service, string $method, array $fields): Response
    {
        $path = "/NewIPGServices/$service/{$service}Service";

        return $this->client->send("https://pec.shaparak.ir$path.asmx", soap: new Soap("https://pec.Shaparak.ir$path", $method, ['LoginAccount' => $this->setting('pin')] + $fields, 'requestData'));
    }

    private static function failed(Response $res): PaymentException
    {
        $status = $res->text('Status');

        return $res->failure(self::CODES, $status === '0' ? '' : $status, $res->text('Message') ?: $res->text('faultstring'));
    }
}
