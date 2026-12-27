<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Saman Electronic Payment (SEP), and BluPay for the terminals that have it.
 *
 * Its documentation is version 3.6 of the internet gateway's guide.
 *
 * @see https://sep.ir
 */
final class Saman extends Driver implements Reverses
{
    public const REQUIRED = ['terminal_id'];

    private const PAGE = 'https://sep.shaparak.ir/OnlinePG/OnlinePG';

    private const START_CODES = [
        '5' => Code::InvalidRequest,
        '8' => Code::InvalidIp,
        '10' => Code::PaymentNotFound,
        '11' => Code::NotAllowed,
        '12' => Code::InvalidMerchant,
        '21' => Code::InvalidRequest,
    ];

    private const CODES = [
        '-2' => Code::PaymentNotFound,
        '-6' => Code::VerifyExpired,
        '-104' => Code::MerchantInactive,
        '-105' => Code::InvalidMerchant,
        '-106' => Code::InvalidIp,
        '2' => Code::UnknownResult, // a repeat, whose answer has no payment
        '5' => Code::NotPaid, // the money went back
    ];

    public function info(): Info
    {
        return new Info($this->name, 'سامان', Kind::Bank);
    }

    /** The customer has 20 minutes to pay. */
    public function start(Order $order, Payment $payment): void
    {
        $res = $this->client->send('https://sep.shaparak.ir/onlinepg/onlinepg', $order->extra + [
            'action' => 'token',
            'TerminalId' => $this->setting('terminal_id'),
            'Amount' => $order->amount->rials,
            'ResNum' => $order->id,
            'RedirectUrl' => $order->callbackUrl,
        ] + self::filled(['CellNumber' => preg_replace('/^0/', '', $order->mobile()) ?? '']));
        if ($res->text('status') !== '1') {
            throw $res->failure(self::START_CODES, $res->text('errorCode'), $res->text('errorDesc'));
        }
        $payment->token = $res->text('token');
        // The header is of the terminals that have BluPay.
        $payment->redirectUrl = $res->header('X-IPG-Url') ?: self::PAGE;
        // GetMethod brings the customer back with a GET.
        $payment->redirectFields = ['Token' => $payment->token, 'GetMethod' => 'true'];
    }

    /**
     * Works for 30 minutes after the payment. Saman knows the payment only by
     * the receipt of the callback.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('ResNum'), $payment->id, 'ResNum');
            self::same($callback->get('Token') ?: $payment->token, $payment->token, 'Token');
            [$state, $status, $receipt] = [$callback->get('State'), $callback->get('Status'), $callback->get('RefNum')];
            if ($status === '1') {
                throw new PaymentException(Code::Canceled, $status, $state);
            }
            if ($state !== 'OK' || $receipt === '') {
                throw new PaymentException(Code::NotPaid, $status, $state);
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }

        $res = $this->send('VerifyTransaction', $payment);
        [$code, $amount] = [$res->text('ResultCode'), $res->int('TransactionDetail', 'OrginalAmount')];
        if ($code !== '0' && ($code !== '2' || $amount === 0)) {
            throw $res->failure(self::CODES, $code, $res->text('ResultDescription'));
        }
        $payment->took(Money::rial($amount));
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('TransactionDetail', 'RRN');
        $payment->card = $res->text('TransactionDetail', 'MaskedPan');
        $payment->cardHash = $res->text('TransactionDetail', 'HashedPan');
        $payment->alreadyVerified = $code === '2';
    }

    /** Works for 50 minutes after the payment. */
    public function reverse(Payment $payment): void
    {
        $res = $this->send('ReverseTransaction', $payment);
        // A repeat is a reverse whose first answer was lost.
        if (! in_array($res->text('ResultCode'), ['0', '2'], true)) {
            throw $res->failure(self::CODES, $res->text('ResultCode'), $res->text('ResultDescription'));
        }
        $payment->status = Status::Reversed;
    }

    private function send(string $method, Payment $payment): Response
    {
        return $this->client->send("https://sep.shaparak.ir/verifyTxnRandomSessionkey/ipg/$method", [
            'RefNum' => $payment->reference,
            'TerminalNumber' => (int) $this->setting('terminal_id'),
        ]);
    }
}
