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
 * Sepehr, of Bank Saderat.
 *
 * This follows the packages that work with it.
 */
final class Sepehr extends Driver implements Reverses
{
    public const REQUIRED = ['terminal_id'];

    private const CODES = [
        '-1' => Code::PaymentNotFound,
        '-2' => Code::InvalidIp,
        '-3' => Code::GatewayError,
        '-4' => Code::InvalidState,
        '-5' => Code::InvalidIp,
        '-6' => Code::NotAllowed,
        '-7' => Code::CallbackMismatch,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'سپهر صادرات', Kind::Bank);
    }

    public function start(Order $order, Payment $payment): void
    {
        $terminal = $this->setting('terminal_id');
        $res = $this->send('GetToken', $order->extra + self::filled([
            'TerminalID' => $terminal,
            'InvoiceID' => (string) self::number($order->id),
            'Amount' => (string) $order->amount->rials,
            'callbackURL' => $order->callbackUrl,
            'CellNumber' => $order->customer->mobile,
            'Payload' => $order->description,
        ]));
        $payment->token = $res->text('Accesstoken');
        if ($res->text('Status') !== '0' || $payment->token === '') {
            throw $res->failure(self::CODES, $res->text('Status'), $res->text('Message'));
        }
        $payment->redirectUrl = 'https://sepehr.shaparak.ir:8080/Pay';
        // getMethod brings the customer back with a GET.
        $payment->redirectFields = ['token' => $payment->token, 'terminalID' => $terminal, 'getMethod' => '1'];
    }

    /** Sepehr knows the payment only by the receipt of the callback. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('invoiceid'), (string) self::number($payment->id), 'invoiceid');
            [$code, $receipt] = [$callback->get('respcode'), $callback->get('digitalreceipt')];
            if ($code !== '0' || $receipt === '') {
                throw new PaymentException($code === '-1' ? Code::Canceled : Code::NotPaid, $code, $callback->get('respmsg'));
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
            $payment->trackingCode = $callback->get('rrn');
            $payment->card = $callback->get('cardnumber');
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $res = $this->act('Advice', $payment);
        $payment->took(Money::rial($res->int('ReturnId')));
        $payment->status = Status::Paid;
        $payment->alreadyVerified = strtolower($res->text('Status')) === 'duplicate';
    }

    /** For a terminal that may do it. Calling it again is no error. */
    public function reverse(Payment $payment): void
    {
        $this->act('Rollback', $payment);
        $payment->status = Status::Reversed;
    }

    private function act(string $path, Payment $payment): Response
    {
        $res = $this->send($path, ['digitalreceipt' => $payment->reference, 'Tid' => $this->setting('terminal_id')]);
        // ReturnId is the amount, or the code of an error.
        if (! in_array(strtolower($res->text('Status')), ['ok', 'duplicate'], true) || $res->int('ReturnId') <= 0) {
            throw $res->failure(self::CODES, $res->text('ReturnId'), $res->text('Message'));
        }

        return $res;
    }

    /** @param  array<string, mixed>  $form */
    private function send(string $path, array $form): Response
    {
        return $this->client->send("https://sepehr.shaparak.ir:8081/V1/PeymentApi/$path", form: $form);
    }
}
