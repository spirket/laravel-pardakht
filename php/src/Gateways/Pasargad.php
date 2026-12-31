<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payer;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Pasargad Electronic Payment (PEP).
 *
 * @see https://github.com/pep-ipg/Dorsa-IPG-pasargad
 */
final class Pasargad extends Driver implements ChecksStatus, Reverses
{
    public const REQUIRED = ['username', 'password', 'terminal_number'];

    public const DEFAULTS = ['url' => 'https://pep.shaparak.ir/dorsa1'];

    public const PAYER_CHECKS = [PayerCheck::NationalCode, PayerCheck::Mobile];

    private const CODES = [
        '1' => Code::NotPaid,
        '2' => Code::UnknownResult,
        '401' => Code::InvalidCredentials,
        '500' => Code::GatewayError,
        '13000' => Code::InvalidRequest,
        '13001' => Code::InvalidCredentials,
        '13002' => Code::InvalidCredentials,
        '13003' => Code::DuplicateOrder,
        '13004' => Code::InvalidCredentials,
        '13005' => Code::GatewayError,
        '13008' => Code::InvalidCredentials,
        '13009' => Code::PaymentNotFound,
        '13016' => Code::PaymentNotFound,
        '13018' => Code::PaymentNotFound,
        '13021' => Code::Canceled,
        '13022' => Code::NotPaid,
        '13025' => Code::NotPaid,
        '13027' => Code::PayerMismatch, // the mobile is not of the card's owner
        '13028' => Code::InvalidCallbackUrl,
        '13029' => Code::InvalidState, // it was confirmed
        '13030' => Code::NotPaid,
        '13033' => Code::NotPaid, // it was reversed
        '13035' => Code::InvalidState,
        '13045' => Code::Canceled,
        '13047' => Code::InvalidMerchant,
        '13049' => Code::InProgress,
        '13055' => Code::AmountOutOfRange,
        '13062' => Code::DuplicateOrder,
        '13068' => Code::AmountOutOfRange,
        '13075' => Code::VerifyExpired,
        '13076' => Code::InvalidState,
        '13082' => Code::NotPaid,
        '13084' => Code::GatewayError,
        '13085' => Code::GatewayError,
        '13091' => Code::GatewayError,
        '13094' => Code::DuplicateOrder,
        '13096' => Code::GatewayError,
        '13099' => Code::InvalidMerchant,
        '13300' => Code::MerchantInactive,
        '13301' => Code::InvalidMerchant,
        '13303' => Code::InvalidCredentials,
        '13323' => Code::PayerMismatch, // the national code is not of the card's owner
        '13319' => Code::GatewayError,
        '13329' => Code::GatewayError,
        '13343' => Code::InvalidMerchant,
        '13350' => Code::InvalidRequest,
        '13351' => Code::InvalidRequest,
        '13352' => Code::InvalidCredentials,
        '13354' => Code::NotAllowed,
        '13371' => Code::NotAllowed,
        '13399' => Code::InvalidMerchant,
        '13407' => Code::InvalidCredentials,
    ];

    // Of a payment that an earlier call confirmed.
    private const DONE = ['13029', '13046'];

    public function info(): Info
    {
        return new Info($this->name, 'پاسارگاد', Kind::Bank, payerChecks: [PayerCheck::Card, ...$this->payerChecks()], hashesCards: true);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('purchase', $this->payer($order->payer) + $order->extra + [
            'invoice' => (string) self::number($order->id),
            'invoiceDate' => self::tehran('Y/m/d H:i:s'),
            'amount' => $order->amount->rials,
            'serviceCode' => 8,
            'serviceType' => 'PURCHASE',
            'terminalNumber' => $this->setting('terminal_number'),
            'callbackApi' => $order->callbackUrl,
        ]);
        $payment->token = $res->text('data', 'urlId');
        $payment->redirectUrl = $res->text('data', 'url');
    }

    /** @return array<string, string> the national code and the mobile only when the contract has their checks */
    private function payer(Payer $payer): array
    {
        $on = $this->payerChecks();

        return self::filled([
            'nationalCode' => in_array(PayerCheck::NationalCode, $on, true) ? $payer->nationalCode : '',
            'mobileNumber' => in_array(PayerCheck::Mobile, $on, true) ? $payer->mobile : '',
            'pans' => $payer->card(), // Pasargad doesn't explain how to write more than one
        ]);
    }

    /** Asks what the customer paid, and then for the money. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        $id = (string) self::number($payment->id);
        if ($callback !== null) {
            self::same($callback->get('invoiceId'), $id, 'invoiceId');
            $status = $callback->get('status');
            match (strtolower($status)) {
                'cancel' => throw new PaymentException(Code::Canceled, $status),
                'failed', 'expire' => throw new PaymentException(Code::NotPaid, $status),
                default => null,
            };
        }
        $res = $this->send('payment-inquiry', ['invoiceId' => $id]);
        $status = $res->text('data', 'status');
        $payment->alreadyVerified = in_array($status, self::DONE, true);
        if ($status === '13022' && $callback === null) {
            throw new PaymentException(Code::InProgress, $status);
        }
        if (! $payment->alreadyVerified && ! in_array($status, ['0', '13031', '13034'], true)) {
            throw $res->failure(self::CODES, $status, '');
        }
        self::sameAmount($res->int('data', 'amount'), $payment, $payment->alreadyVerified);
        $payment->trackingCode = $res->text('data', 'referenceNumber');
        $payment->card = $res->text('data', 'cardNumber');
        $payment->cardHash = $res->text('data', 'hashedCardNumber');
        if (! $payment->alreadyVerified) {
            $res = $this->send('confirm-transactions', self::named($payment), ...self::DONE);
            $payment->alreadyVerified = $res->text('resultCode') !== '0';
            $payment->card = $res->text('data', 'maskedCardNumber') ?: $payment->card;
            $payment->cardHash = $res->text('data', 'hashedCardNumber') ?: $payment->cardHash;
        }
        $payment->status = Status::Paid;
    }

    public function status(Payment $payment): void
    {
        $status = $this->send('payment-inquiry', ['invoiceId' => (string) self::number($payment->id)])->text('data', 'status');
        $payment->status = match ($status) {
            '13029', '13046' => Status::Paid,
            '13034' => Status::Verified,
            '0', '13022', '13031' => Status::Pending,
            '13021', '13045' => Status::Canceled,
            '13025', '13030' => Status::Failed,
            '13033' => Status::Reversed,
            default => throw new PaymentException(self::CODES[$status] ?? Code::UnknownError, $status),
        };
    }

    /**
     * Works for a paid payment that verify, which confirms, was not called for.
     * Pasargad reverses only what its own softer verify had, so that goes first.
     */
    public function reverse(Payment $payment): void
    {
        if ($this->send('verify-transactions', self::named($payment), '13033')->text('resultCode') === '0') {
            $this->send('reverse-transactions', self::named($payment), '13033');
        }
        $payment->status = Status::Reversed;
    }

    /** @return array<string, mixed> */
    private static function named(Payment $payment): array
    {
        return ['invoice' => (string) self::number($payment->id), 'urlId' => $payment->token];
    }

    /**
     * @param  array<string, mixed>  $body
     * @param  string  $done  the codes of what an earlier call did
     */
    private function send(string $path, array $body, string ...$done): Response
    {
        $url = $this->setting('url');
        $res = $this->client->sendWithToken([$url, $this->setting('username')], $this->login(...), "$url/api/payment/$path", $body);
        $code = $res->text('resultCode');
        if ($code !== '0' && ! in_array($code, $done, true)) {
            throw $res->failure(self::CODES, $code, $res->text('resultMsg'));
        }

        return $res;
    }

    /**
     * Pasargad doesn't tell how long a token lives, and a 401 brings a new one.
     *
     * @return array{string, int}
     */
    private function login(): array
    {
        $res = $this->client->send($this->setting('url').'/token/getToken', ['username' => $this->setting('username'), 'password' => $this->setting('password')]);
        if ($res->text('token') === '') {
            throw $res->failure(self::CODES, $res->text('resultCode'), $res->text('resultMsg'));
        }

        return [$res->text('token'), 300];
    }
}
