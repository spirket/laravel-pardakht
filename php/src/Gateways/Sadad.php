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
 * Sadad, of Bank Melli.
 *
 * This follows the packages that work with it.
 */
final class Sadad extends Driver
{
    public const REQUIRED = ['merchant_id', 'terminal_id', 'key'];

    private const HOST = 'https://sadad.shaparak.ir';

    private const CODES = [
        '-1' => Code::PaymentNotFound,
        '3' => Code::MerchantInactive,
        '23' => Code::InvalidMerchant,
        '58' => Code::NotAllowed,
        '61' => Code::AmountOutOfRange,
        '101' => Code::VerifyExpired,
        '1000' => Code::InvalidRequest,
        '1001' => Code::InvalidRequest,
        '1002' => Code::GatewayError,
        '1003' => Code::InvalidIp,
        '1004' => Code::InvalidMerchant,
        '1005' => Code::GatewayError,
        '1006' => Code::GatewayError,
        '1011' => Code::DuplicateOrder,
        '1012' => Code::InvalidCredentials,
        '1015' => Code::GatewayError,
        '1017' => Code::AmountOutOfRange,
        '1018' => Code::InvalidRequest,
        '1020' => Code::MerchantInactive,
        '1023' => Code::InvalidCallbackUrl,
        '1024' => Code::InvalidRequest,
        '1025' => Code::InvalidCredentials,
        '1026' => Code::InvalidRequest,
        '1027' => Code::InvalidMerchant,
        '1028' => Code::InvalidMerchant,
        '1029' => Code::InvalidIp,
        '1030' => Code::InvalidCallbackUrl,
        '1033' => Code::MerchantInactive,
        '1036' => Code::InvalidRequest,
        '1037' => Code::InvalidMerchant,
        '1053' => Code::InvalidCredentials,
        '1055' => Code::InvalidRequest,
        '1056' => Code::GatewayError,
        '1058' => Code::GatewayError,
        '1064' => Code::GatewayError,
        '1065' => Code::GatewayError,
        '1066' => Code::GatewayError,
        '1068' => Code::GatewayError,
        '1072' => Code::InvalidRequest,
        '1101' => Code::AmountOutOfRange,
        '1103' => Code::PaymentNotFound,
        '1104' => Code::InvalidRequest,
        '1105' => Code::NotPaid, // the money went back
    ];

    public function info(): Info
    {
        return new Info($this->name, 'سداد ملی', Kind::Bank);
    }

    public function start(Order $order, Payment $payment): void
    {
        $id = self::number($order->id);
        $res = $this->send('/api/v0/Request/PaymentRequest', $order->extra + [
            'MerchantId' => $this->setting('merchant_id'),
            'TerminalId' => $this->setting('terminal_id'),
            'Amount' => $order->amount->rials,
            'OrderId' => $id,
            'LocalDateTime' => self::tehran('m/d/Y g:i:s a'),
            'ReturnUrl' => $order->callbackUrl,
            'AdditionalData' => $order->description,
        ] + self::filled(['UserId' => $order->customer->mobile]), $this->setting('terminal_id').";$id;".$order->amount->rials);
        $payment->token = $res->text('Token');
        $payment->redirectUrl = self::HOST.'/Purchase?Token='.urlencode($payment->token);
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('token') ?: $callback->get('Token'), $payment->token, 'token');
            if ($callback->get('ResCode') !== '0') {
                throw new PaymentException(Code::NotPaid, $callback->get('ResCode'), $callback->get('Description'));
            }
        }
        $res = $this->send('/VPG/api/v0/Advice/Verify', ['Token' => $payment->token], $payment->token);
        if ($res->int('Amount') > 0) { // some of its answers have no amount
            $payment->took(Money::rial($res->int('Amount')));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('SystemTraceNo');
        $payment->reference = $res->text('RetrivalRefNo');
        $payment->card = $callback?->get('PrimaryAccNo') ?? '';
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $path, array $body, string $signed): Response
    {
        $res = $this->client->send(self::HOST.$path, $body + ['SignData' => $this->sign($signed)]);
        if ($res->text('ResCode') !== '0') {
            throw $res->failure(self::CODES, $res->text('ResCode'), $res->text('Description'));
        }

        return $res;
    }

    /** Encrypts text with triple DES, which is what Sadad asks for. */
    private function sign(string $text): string
    {
        $key = base64_decode($this->setting('key'), true);
        if ($key === false || strlen($key) !== 24) {
            throw new PaymentException(Code::InvalidCredentials, '', 'the key must be 24 bytes in base64');
        }

        return (string) openssl_encrypt($text, 'des-ede3', $key);
    }
}
