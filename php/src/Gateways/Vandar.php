<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\CancelsPayouts;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\HasPhotos;
use Negahi\Pardakht\Contracts\Inquires;
use Negahi\Pardakht\Contracts\InquiresRegistry;
use Negahi\Pardakht\Contracts\PaysOut;
use Negahi\Pardakht\Contracts\Refunds;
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
 * Vandar.
 *
 * @see https://docs.vandar.io
 */
final class Vandar extends Driver implements CancelsPayouts, ChecksStatus, HasPhotos, Inquires, InquiresRegistry, PaysOut, Refunds
{
    use VandarServices;

    public const REQUIRED = ['api_key'];

    public const SERVICES = [['business', 'refresh_token']];

    private const CODES = [
        'IPG_TRANSACTION_AMOUNT_LIMIT_EXCEEDED' => Code::AmountOutOfRange,
        'IPG_DAILY_TRANSACTION_COUNT_LIMIT_EXCEEDED' => Code::NotAllowed,
        'IPG_DAILY_TRANSACTION_AMOUNT_LIMIT_EXCEEDED' => Code::NotAllowed,
    ];

    private const SERVICE_URL = 'https://api.vandar.io/';

    private const SERVICE_CODES = [
        'business_not_found' => Code::InvalidMerchant,
        'business_inactive' => Code::MerchantInactive,
        'permission_denied' => Code::NotAllowed,
        'iban_in_black_list' => Code::NotAllowed,
        'reached_iban_daily_limit' => Code::NotAllowed,
        'unprocessable_entity' => Code::InvalidRequest,
        'refund_validation_failed' => Code::InvalidRequest,
        'not_enough_resource' => Code::InsufficientBalance,
        'insufficient_fee_wallet_balance' => Code::InsufficientBalance,
        'insufficient_wallet_balance' => Code::InsufficientBalance,
        'refund_insufficient_balance' => Code::InsufficientBalance,
        'refund_amount_below_minimum' => Code::AmountOutOfRange,
        'refund_amount_exceeds_transaction' => Code::RefundExceedsPayment,
        'refund_amount_exceeds_remaining' => Code::RefundExceedsPayment,
        'refund_invalid_transaction_status' => Code::RefundNotAllowed,
        'refund_unsupported_port' => Code::RefundNotAllowed,
        'refund_transaction_not_found' => Code::PaymentNotFound,
        'refund_fee_calculation_failed' => Code::RefundFailed,
        'refund_service_error' => Code::GatewayError,
        'iban_inquiry_problem' => Code::GatewayError,
        'server_error' => Code::GatewayError,
        'PROVIDER_ERROR' => Code::GatewayError,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'وندار', $this->setting('api_key') === '' ? Kind::Services : Kind::Facilitator, Money::rial(1_000), payerChecks: [PayerCheck::NationalCode, PayerCheck::Cards], hashesCards: true);
    }

    public function start(Order $order, Payment $payment): void
    {
        $payer = $order->payer;
        if ($payer->nationalCode !== '' && $order->mobile() === '') {
            throw new PaymentException(Code::InvalidRequest, '', "Vandar checks the national code only with the payer's mobile");
        }
        if (count($payer->cards) > 10) {
            throw new PaymentException(Code::InvalidRequest, '', 'Vandar takes at most 10 cards');
        }
        $res = $this->send('send', array_filter(['national_code' => $payer->nationalCode, 'valid_card_number' => $payer->cards]) + $order->extra + [
            'amount' => $order->amount->rials,
            'callback_url' => $order->callbackUrl,
            'factorNumber' => $order->id,
        ] + self::filled(['mobile_number' => $order->mobile(), 'description' => $order->description]));
        if ($res->text('status') !== '1') {
            throw self::failure($res);
        }
        $payment->token = $res->text('token');
        $payment->redirectUrl = "https://ipg.vandar.io/v4/$payment->token";
    }

    /**
     * Works for 20 minutes. Vandar answers a verify only once, so the transaction
     * comes first and tells whether an earlier one was lost.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('token'), $payment->token, 'token');
            if ($callback->get('payment_status') !== 'OK') {
                throw new PaymentException(Code::NotPaid, $callback->get('payment_status'));
            }
        }
        $res = $this->send('transaction', ['token' => $payment->token]);
        $code = $res->text('code');
        match ($code) {
            '1', '2' => null,
            '3' => throw new PaymentException(Code::VerifyExpired, $code, $res->text('message')),
            '4' => throw new PaymentException(Code::NotPaid, $code, $res->text('message')),
            default => throw self::failure($res),
        };
        // The amount has the fee too when the customer pays it.
        if ($res->int('amount') < $payment->amount->rials) {
            throw new PaymentException(Code::AmountMismatch, '', 'the payment is of '.$res->text('amount'));
        }
        $payment->trackingCode = $res->text('transId');
        $payment->reference = $res->text('trackingCode') ?: $res->text('refnumber');
        $payment->card = $res->text('cardNumber');
        $payment->cardHash = $res->text('cid') ?: $res->text('CID');
        $payment->alreadyVerified = $code === '2';

        if (! $payment->alreadyVerified) {
            $res = $this->send('verify', ['token' => $payment->token]);
            if ($res->text('status') !== '1') {
                throw self::failure($res);
            }
        }
        $payment->status = Status::Paid;
    }

    public function status(Payment $payment): void
    {
        $res = $this->send('transaction', ['token' => $payment->token]);
        $payment->status = match ($res->text('code')) {
            '1' => Status::Pending,
            '2' => Status::Paid,
            '3', '4' => Status::Failed,
            default => throw self::failure($res),
        };
    }

    private static function failure(Response $res): PaymentException
    {
        $errors = $res->list('errors');
        $message = $res->text('message') ?: ($errors === [] ? '' : $errors[0]->text());
        $code = $res->text('code');

        return $code === '0' ? new PaymentException(Code::PaymentNotFound, $code, $message) : $res->failure(self::CODES, $code, $message);
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Response
    {
        return $this->client->send("https://ipg.vandar.io/api/v4/$method", $body + ['api_key' => $this->setting('api_key')]);
    }
}
