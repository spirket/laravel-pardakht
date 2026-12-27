<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * IranKish.
 *
 * @see https://www.irankish.com/page/download_module
 */
final class IranKish extends Driver implements ChecksStatus, Reverses
{
    public const REQUIRED = ['terminal_id', 'acceptor_id', 'password', 'public_key'];

    public const PAYER_CHECKS = [PayerCheck::NationalCode];

    private const HOST = 'https://ikc.shaparak.ir';

    private const CODES = [
        '02' => Code::NotPaid, // it was reversed
        '03' => Code::InvalidMerchant,
        '05' => Code::NotPaid,
        '12' => Code::InvalidRequest,
        '13' => Code::AmountOutOfRange,
        '14' => Code::NotPaid,
        '17' => Code::Canceled,
        '25' => Code::PaymentNotFound,
        '30' => Code::InvalidRequest,
        '31' => Code::PayerMismatch,
        '34' => Code::NotPaid,
        '40' => Code::Unsupported,
        '51' => Code::NotPaid,
        '54' => Code::NotPaid,
        '55' => Code::NotPaid,
        '56' => Code::NotPaid,
        '57' => Code::NotAllowed,
        '58' => Code::NotAllowed,
        '61' => Code::AmountOutOfRange,
        '62' => Code::NotPaid,
        '63' => Code::InvalidCredentials,
        '64' => Code::InvalidRequest,
        '65' => Code::NotPaid,
        '75' => Code::NotPaid,
        '78' => Code::NotPaid,
        '79' => Code::NotPaid,
        '80' => Code::GatewayError,
        '84' => Code::GatewayError,
        '86' => Code::GatewayError,
        '90' => Code::GatewayError,
        '91' => Code::GatewayError,
        '92' => Code::GatewayError,
        '94' => Code::DuplicateOrder,
        '96' => Code::GatewayError,
        '97' => Code::InvalidCredentials,
        '901' => Code::InvalidRequest,
        '902' => Code::InvalidRequest,
        '905' => Code::InvalidRequest,
        '906' => Code::NotPaid,
        '907' => Code::InvalidCallbackUrl,
        '909' => Code::InvalidMerchant,
        '910' => Code::InvalidRequest,
        '911' => Code::InvalidRequest,
        '912' => Code::NotAllowed,
        '913' => Code::InvalidRequest,
        '914' => Code::InvalidIp,
        '915' => Code::InvalidMerchant,
        '916' => Code::InvalidMerchant,
        '918' => Code::MerchantInactive,
        '919' => Code::InvalidRequest,
        '920' => Code::PaymentNotFound,
        '921' => Code::NotPaid,
        '922' => Code::InvalidCredentials,
        '928' => Code::AmountOutOfRange,
        '936' => Code::InvalidCallbackUrl,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'ایران‌کیش', Kind::Bank, payerChecks: $this->payerChecks());
    }

    public function start(Order $order, Payment $payment): void
    {
        $payer = $order->payer->nationalCode === '' || $this->payerChecks() === [] ? []
            : ['additionalParameters' => [['key' => 'nationalId', 'value' => $order->payer->nationalCode]]];
        $res = $this->client->send(self::HOST.'/api/v3/tokenization/make', [
            'authenticationEnvelope' => $this->envelope($order->amount),
            'request' => $payer + $order->extra + [
                'acceptorId' => $this->setting('acceptor_id'),
                'terminalId' => $this->setting('terminal_id'),
                'transactionType' => 'Purchase',
                'amount' => $order->amount->rials,
                'requestId' => (string) self::number($order->id),
                'requestTimestamp' => time(),
                'revertUri' => $order->callbackUrl,
                'billInfo' => null,
                'paymentId' => null,
            ],
        ]);
        $payment->token = $res->text('result', 'token');
        if ($res->text('responseCode') !== '00' || $payment->token === '') {
            throw self::failed($res);
        }
        $payment->redirectUrl = self::HOST.'/iuiv3/IPG/Index/';
        $payment->redirectFields = ['tokenIdentity' => $payment->token];
    }

    /** IranKish knows the payment by its token and the two numbers of the callback. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('token'), $payment->token, 'token');
            $code = $callback->get('responseCode');
            if ($code !== '00') {
                throw new PaymentException(match ($code) {
                    '17' => Code::Canceled,
                    '31' => Code::PayerMismatch,
                    default => Code::NotPaid,
                }, $code);
            }
            $receipt = $callback->get('retrievalReferenceNumber');
            if ($receipt === '') {
                throw new PaymentException(Code::NotPaid, '', 'the callback has no retrievalReferenceNumber');
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
            $payment->card = $callback->get('maskedPan');
            $payment->meta = ['trace' => $callback->get('systemTraceAuditNumber')];
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $res = $this->confirm('purchase', $payment);
        if ($res->text('responseCode') !== '00' || ! $res->true('status')) {
            throw self::failed($res);
        }
        if ($res->text('result', 'amount') !== '') {
            $payment->took(Money::rial($res->int('result', 'amount')));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->reference;
    }

    /** Works until 23:45 of the same day, for a terminal that may do it. Calling it again is no error. */
    public function reverse(Payment $payment): void
    {
        $res = $this->confirm('reversePurchase', $payment);
        if (! in_array($res->text('responseCode'), ['00', '02', '2'], true)) {
            throw self::failed($res);
        }
        $payment->status = Status::Reversed;
    }

    /**
     * Finds the payment by its token, and brings the two numbers of the callback,
     * so verify works after it for a customer who never came back. A payment that
     * is paid and not verified is pending.
     */
    public function status(Payment $payment): void
    {
        $res = $this->client->send(self::HOST.'/api/v3/inquiry/single', [
            'passPhrase' => $this->setting('password'),
            'terminalId' => $this->setting('terminal_id'),
            'findOption' => 2, // by the token
            'tokenIdentity' => $payment->token,
        ]);
        if ($res->text('responseCode') !== '00' || ! $res->true('status')) {
            throw self::failed($res);
        }
        $found = $res->at('result');
        $list = $found->list();
        if (count($list) === 1) {
            $found = $list[0];
        }
        $code = $found->text('responseCode');
        if ($code !== '' && $code !== '00') {
            throw $res->failure(self::CODES, $code, $found->text('description'));
        }
        $receipt = $found->text('retrievalReferenceNumber');
        if ($receipt === '') {
            throw new PaymentException(Code::InProgress, '', 'the answer has no retrievalReferenceNumber');
        }
        if ($found->text('amount') !== '') {
            $payment->took(Money::rial($found->int('amount')));
        }
        if ($payment->reference === '') {
            $payment->reference = $receipt;
            $payment->card = $found->text('maskedPan');
            $payment->meta = ['trace' => $found->text('systemTraceAuditNumber')];
        }
        $payment->status = match (true) {
            $found->true('isReversed') => Status::Reversed,
            $found->true('isVerified') => Status::Paid,
            default => Status::Pending,
        };
        if ($payment->status === Status::Paid) {
            $payment->trackingCode = $payment->reference;
        }
    }

    private function confirm(string $path, Payment $payment): Response
    {
        return $this->client->send(self::HOST."/api/v3/confirmation/$path", [
            'terminalId' => $this->setting('terminal_id'),
            'retrievalReferenceNumber' => $payment->reference,
            'systemTraceAuditNumber' => $payment->meta['trace'] ?? '',
            'tokenIdentity' => $payment->token,
        ]);
    }

    private static function failed(Response $res): PaymentException
    {
        $code = $res->text('responseCode');

        return $res->failure(self::CODES, $code === '00' ? '' : $code, $res->text('description'));
    }

    /**
     * Proves who asks: the terminal, the password, and the amount, which a new
     * AES key encrypts, and that key, which the public key encrypts.
     *
     * @return array{data: string, iv: string}
     */
    private function envelope(Money $amount): array
    {
        $secret = $this->setting('terminal_id').$this->setting('password').sprintf('%012d00', $amount->rials);
        if (! ctype_xdigit($secret) || strlen($secret) % 2 === 1) {
            throw new PaymentException(Code::InvalidCredentials, '', 'the terminal ID and the password must be hex digits');
        }
        // The PEM can be on one line in .env.
        $base64 = preg_replace('/-----[^-]+-----|\\\\n|\s/', '', $this->setting('public_key')) ?? '';
        $public = openssl_pkey_get_public("-----BEGIN PUBLIC KEY-----\n".chunk_split($base64, 64, "\n").'-----END PUBLIC KEY-----');
        if ($public === false) {
            throw new PaymentException(Code::InvalidCredentials, '', 'the public key is not a PEM');
        }

        [$key, $iv] = [random_bytes(16), random_bytes(16)];
        $sealed = (string) openssl_encrypt((string) hex2bin($secret), 'aes-128-cbc', $key, OPENSSL_RAW_DATA, $iv);
        openssl_public_encrypt($key.hash('sha256', $sealed, true), $data, $public);

        return ['data' => bin2hex($data), 'iv' => bin2hex($iv)];
    }
}
