<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * IranKish.
 *
 * This follows the packages that work with it.
 */
final class IranKish extends Driver
{
    public const REQUIRED = ['terminal_id', 'acceptor_id', 'password', 'public_key'];

    private const HOST = 'https://ikc.shaparak.ir';

    private const CODES = [
        '02' => Code::NotPaid, // it was reversed
        '03' => Code::InvalidMerchant,
        '17' => Code::Canceled,
        '25' => Code::PaymentNotFound,
        '30' => Code::InvalidRequest,
        '40' => Code::Unsupported,
        '57' => Code::NotAllowed,
        '58' => Code::NotAllowed,
        '61' => Code::AmountOutOfRange,
        '63' => Code::InvalidCredentials,
        '64' => Code::InvalidRequest,
        '86' => Code::GatewayError,
        '94' => Code::DuplicateOrder,
        '96' => Code::GatewayError,
        '97' => Code::InvalidCredentials,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'ایران‌کیش', Kind::Bank);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->client->send(self::HOST.'/api/v3/tokenization/make', [
            'authenticationEnvelope' => $this->envelope($order->amount),
            'request' => $order->extra + [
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
                throw new PaymentException($code === '17' ? Code::Canceled : Code::NotPaid, $code);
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
        $res = $this->client->send(self::HOST.'/api/v3/confirmation/purchase', [
            'terminalId' => $this->setting('terminal_id'),
            'retrievalReferenceNumber' => $payment->reference,
            'systemTraceAuditNumber' => $payment->meta['trace'] ?? '',
            'tokenIdentity' => $payment->token,
        ]);
        if ($res->text('responseCode') !== '00' || ! $res->true('status')) {
            throw self::failed($res);
        }
        if ($res->text('result', 'amount') !== '') {
            $payment->took(Money::rial($res->int('result', 'amount')));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->reference;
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
