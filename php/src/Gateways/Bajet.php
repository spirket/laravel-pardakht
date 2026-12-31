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
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Bajet, which is paid in installments.
 *
 * This follows the packages that work with it.
 */
final class Bajet extends Driver implements ChecksStatus
{
    public const REQUIRED = ['username', 'password', 'terminal_id'];

    public const DEFAULTS = ['url' => 'https://jetpay.mybajet.ir'];

    public function info(): Info
    {
        return new Info($this->name, 'باجت', Kind::PayLater);
    }

    /**
     * $extra can have the customer's "nationalId", and the "basketItems" with the
     * brand and product type that Bajet has numbers for.
     */
    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('order', $order->extra + [
            'orderId' => $order->id,
            'amount' => $order->amount->rials,
            'returnUrl' => $order->callbackUrl,
        ] + self::filled(['mobile' => $order->mobile()]));
        $payment->token = $res->text('referenceId');
        $payment->redirectUrl = $res->text('referUrl');
    }

    /** Asks for the money after Bajet tells that the customer paid it. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        $res = $this->inquire($payment);
        $status = $res->text('finalStatus');
        self::sameAmount($res->int('amount'), $payment, $status === 'VERIFIED');
        switch ($status) {
            case 'VERIFIED':
                $payment->alreadyVerified = true;
                break;
            case 'SUCCESS':
                $res = $this->send('verify', self::reference($payment));
                $payment->took(Money::rial($res->int('creditAmount') + $res->int('cashAmount')));
                break;
            case 'INIT':
            case 'PEND':
                throw new PaymentException(Code::InProgress, $status);
            case 'FAILED':
            case 'REVERSE':
            case 'REFUND':
                throw new PaymentException(Code::NotPaid, $status);
            default:
                throw new PaymentException(Code::UnknownError, $status);
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->token;
    }

    public function status(Payment $payment): void
    {
        $status = $this->inquire($payment)->text('finalStatus');
        $payment->status = match ($status) {
            'INIT', 'PEND', 'SUCCESS' => Status::Pending,
            'VERIFIED' => Status::Paid,
            'REVERSE' => Status::Reversed,
            'REFUND' => Status::Refunded,
            'FAILED' => Status::Failed,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    private function inquire(Payment $payment): Body
    {
        return $this->send('inquiry', self::reference($payment));
    }

    /** @return array<string, mixed> */
    private static function reference(Payment $payment): array
    {
        return ['referenceId' => $payment->token];
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $path, array $body): Body
    {
        $url = $this->setting('url');

        return self::result($this->client->sendWithToken([$url, $this->setting('terminal_id'), $this->setting('username')], $this->login(...), "$url/api/v1/jetpay/$path", $body));
    }

    private static function result(Response $res): Body
    {
        if (! $res->ok() || ! $res->true('success')) {
            throw $res->failure([], $res->text('result', 'error', 'code'), $res->text('result', 'error', 'message'));
        }

        return $res->at('result');
    }

    /**
     * Bajet doesn't tell how long a token lives, and a 401 brings a new one.
     *
     * @return array{string, int}
     */
    private function login(): array
    {
        $res = self::result($this->client->send($this->setting('url').'/api/v1/jetpay/token', [
            'username' => $this->setting('username'),
            'password' => $this->setting('password'),
            'terminalId' => $this->setting('terminal_id'),
        ]));

        return [$res->text('token'), 1200];
    }
}
