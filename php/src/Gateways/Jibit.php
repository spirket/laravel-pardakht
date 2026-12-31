<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Inquires;
use Negahi\Pardakht\Contracts\InquiresRegistry;
use Negahi\Pardakht\Contracts\PaysOut;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payer;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Jibit's payment gateway (PPG). It takes an order's id only once.
 *
 * @see https://napi.jibit.ir/ppg/v3/static/docs
 */
final class Jibit extends Driver implements ChecksStatus, Inquires, InquiresRegistry, PaysOut, Refunds, Reverses
{
    use JibitServices;

    public const REQUIRED = ['api_key', 'secret_key'];

    public const SERVICES = [['inquiry_api_key', 'inquiry_secret_key'], ['payout_api_key', 'payout_secret_key']];

    public const PAYER_CHECKS = [PayerCheck::NationalCode, PayerCheck::Cards];

    private const URL = 'https://napi.jibit.ir/ppg/v3/';

    private const CODES = [
        'ip.not_trusted' => Code::InvalidIp,
        'untrusted_client_ip.no_whitelist' => Code::InvalidIp,
        'security.bad_credentials' => Code::InvalidCredentials,
        'security.auth_required' => Code::InvalidCredentials,
        'token.verification_failed' => Code::InvalidCredentials,
        'client.not_active' => Code::MerchantInactive,
        'amount.not_enough' => Code::AmountOutOfRange,
        'amount_plus_wage.permitted_value_exceeded' => Code::AmountOutOfRange,
        'daily_limitation.reached' => Code::NotAllowed,
        'callbackUrl.is_required' => Code::InvalidCallbackUrl,
        'callbackUrl.is_invalid' => Code::InvalidCallbackUrl,
        'clientReferenceNumber.duplicated' => Code::DuplicateOrder,
        'too_many_requests' => Code::TooManyRequests,
        'web.invalid_or_missing_body' => Code::InvalidRequest,
        'purchase.not_found' => Code::PaymentNotFound,
        'purchase.invalid_state' => Code::InvalidState,
        'purchase.already_reversed' => Code::InvalidState,
        'purchase.refunded' => Code::InvalidState,
        'purchase.not_reversible' => Code::RefundNotAllowed,
        'reverse.is_not_enabled' => Code::RefundNotAllowed,
        'reverse.not_supported' => Code::RefundNotAllowed,
        'refund.not_supported' => Code::RefundNotAllowed,
        'balances.not_enough' => Code::RefundFailed,
        'transfer.not_found' => Code::RefundNotFound,
        'server.error' => Code::GatewayError,
    ];

    private const INQUIRY_URL = 'https://napi.jibit.ir/ide/v1/';

    private const PAYOUT_URL = 'https://napi.jibit.ir/cobank/v1/';

    /** The codes of the inquiries that their ends don't tell. */
    private const INQUIRY_CODES = [
        'invalid.credentials' => Code::InvalidCredentials,
        'invalid.request_body' => Code::InvalidRequest,
        'forbidden' => Code::NotAllowed,
        'daily_limit.reached' => Code::NotAllowed,
        'handler.too_many_requests' => Code::TooManyRequests,
        'handler.not_found' => Code::Unsupported,
        'handler.not_implemented' => Code::Unsupported,
        'parameters.not_acceptable' => Code::InvalidRequest,
        'card_type.not_supported' => Code::Unsupported,
        'providers.not_available' => Code::GatewayError,
        'conversion.failed' => Code::GatewayError,
        'server.error' => Code::GatewayError,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'جیبیت', $this->setting('api_key') === '' ? Kind::Services : Kind::Facilitator, Money::rial(5_000), Money::rial(2_000_000_000), payerChecks: $this->payerChecks());
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('POST', 'purchases', $this->payer($order->payer) + $order->extra + [
            'amount' => $order->amount->rials,
            'currency' => 'IRR',
            'callbackUrl' => $order->callbackUrl,
            'clientReferenceNumber' => $order->id,
        ] + self::filled(['payerMobileNumber' => $order->mobile(), 'description' => $order->description]));
        $payment->token = $res->text('purchaseIdStr') ?: $res->text('purchaseId');
        $payment->redirectUrl = $res->text('pspSwitchingUrl');
    }

    /** @return array<string, mixed> only what is on, because Jibit says nothing about the others */
    private function payer(Payer $payer): array
    {
        $on = $this->payerChecks();

        return array_filter([
            'payerNationalCode' => in_array(PayerCheck::NationalCode, $on, true) ? $payer->nationalCode : '',
            'payerCardNumbers' => in_array(PayerCheck::Cards, $on, true) ? $payer->cards : [],
        ]);
    }

    /** Jibit's answer has only a status, so the purchase comes first with the amount and the bank's number. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('purchaseId'), $payment->token, 'purchaseId');
            if ($callback->get('status') === 'FAILED') {
                $reason = $callback->get('failReason');

                throw new PaymentException($reason === 'CANCELLED_BY_USER' ? Code::Canceled : Code::NotPaid, $reason);
            }
        }
        $purchase = $this->purchase($payment);
        self::sameAmount($purchase->int('amount'), $payment, in_array($purchase->text('state'), ['SUCCESS', 'MANUALLY_SUCCESS'], true));
        $payment->trackingCode = $purchase->text('pspRrn') ?: $purchase->text('pspRRN') ?: (string) $callback?->get('pspRRN');
        $payment->card = $purchase->text('pspMaskedCardNumber') ?: (string) $callback?->get('payerMaskedCardNumber');
        $payment->cardHash = $purchase->text('pspHashedCardNumber');

        $state = $purchase->text('state');
        $wrong = match ($state) {
            'IN_PROGRESS' => Code::InProgress,
            'FAILED' => Code::NotPaid,
            'EXPIRED' => Code::VerifyExpired,
            'REVERSED' => Code::InvalidState,
            default => null,
        };
        if ($wrong !== null) {
            throw new PaymentException($wrong, $state);
        }
        if ($state === 'SUCCESS' || $state === 'MANUALLY_SUCCESS') {
            $payment->alreadyVerified = true;
        } else {
            $status = $this->send('POST', 'purchases/'.rawurlencode($payment->token).'/verify')->text('status');
            $payment->alreadyVerified = match ($status) {
                'SUCCESSFUL' => false,
                'ALREADY_VERIFIED' => true,
                'FAILED' => throw new PaymentException(Code::NotPaid, $status),
                'NOT_VERIFIABLE' => throw new PaymentException(Code::InvalidState, $status),
                default => throw new PaymentException(Code::UnknownResult, $status),
            };
        }
        $payment->status = Status::Paid;
    }

    /** Only for the accounts that can. */
    public function reverse(Payment $payment): void
    {
        $status = $this->send('POST', 'purchases/reverse', ['purchaseId' => $payment->token, 'clientReferenceNumber' => $payment->id])->text('status');
        $payment->status = match ($status) {
            'SUCCESSFUL', 'ALREADY_REVERSED' => Status::Reversed,
            'NOT_REVERSIBLE' => throw new PaymentException(Code::RefundNotAllowed, $status),
            'FAILED' => throw new PaymentException(Code::RefundFailed, $status),
            default => throw new PaymentException(Code::UnknownResult, $status),
        };
    }

    public function refund(Payment $payment, Refund $refund): void
    {
        $res = $this->send('POST', 'purchases/refund', ['purchaseId' => $payment->token, 'clientReferenceNumber' => $payment->id, 'amount' => $refund->amount->rials]);
        $refund->trackingCode = $res->text('transferId');
        if ($refund->trackingCode === '') {
            throw new PaymentException(Code::UnknownResult, '', 'the answer has no transferId');
        }
        $refund->status = Status::RefundPending;
    }

    /**
     * Jibit doesn't take the refund's own id, so when the answer to a part of a
     * payment was lost and there is another refund of the same amount, a person
     * must look in Jibit's panel.
     */
    public function refundStatus(Payment $payment, Refund $refund): void
    {
        $res = $this->send('GET', 'purchases/refunds/'.rawurlencode($payment->token));
        if (! $res->has('transfers')) {
            throw new PaymentException(Code::UnknownError, '', 'the answer has no transfers');
        }
        foreach ($res->list('transfers') as $transfer) {
            $id = $transfer->text('transferID') ?: $transfer->text('transferId');
            if ($refund->trackingCode === '' ? $transfer->int('amount') !== $refund->amount->rials : $id !== $refund->trackingCode) {
                continue;
            }
            if ($refund->trackingCode === '' && ! $refund->amount->equals($payment->amount)) {
                throw new PaymentException(Code::UnknownResult, '', "there is a refund of this amount, and it may be another one: $id");
            }
            $refund->trackingCode = $id;
            $refund->status = match ($transfer->text('state')) {
                'TRANSFERRED' => Status::Refunded,
                'FAILED', 'MANUALLY_FAILED', 'CANCELLED' => Status::Failed,
                default => Status::RefundPending,
            };

            return;
        }

        throw new PaymentException(Code::RefundNotFound);
    }

    public function status(Payment $payment): void
    {
        $state = $this->purchase($payment)->text('state');
        $payment->status = match ($state) {
            'SUCCESS', 'MANUALLY_SUCCESS' => Status::Paid,
            'IN_PROGRESS', 'READY_TO_VERIFY' => Status::Pending,
            'FAILED', 'EXPIRED' => Status::Failed,
            'REVERSED' => Status::Reversed,
            'UNKNOWN' => Status::Unknown,
            default => throw new PaymentException(Code::UnknownError, $state),
        };
    }

    private function purchase(Payment $payment): Body
    {
        return $this->send('GET', 'purchases?purchaseId='.urlencode($payment->token))->list('elements')[0] ?? throw new PaymentException(Code::PaymentNotFound);
    }

    /** @param  array<string, mixed>|null  $body */
    private function send(string $method, string $path, ?array $body = null): Response
    {
        $res = $this->client->sendWithToken([self::URL, $this->setting('api_key')], $this->login(...), self::URL.$path, $body, method: $method);
        if (! $res->ok()) {
            throw self::failure($res);
        }

        return $res;
    }

    private static function failure(Response $res): PaymentException
    {
        $error = $res->list('errors')[0] ?? new Body(null);

        return $res->failure(self::CODES, $error->text('code'), $error->text('message'));
    }

    /** @return array{string, int} */
    private function login(): array
    {
        $res = $this->client->send(self::URL.'tokens', ['apiKey' => $this->setting('api_key'), 'secretKey' => $this->setting('secret_key')]);

        return [$res->text('accessToken') ?: throw self::failure($res), 86400];
    }
}
