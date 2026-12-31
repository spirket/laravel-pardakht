<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Refunds;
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
 * Zibal. The merchant "zibal" pays with no money.
 *
 * @see https://help.zibal.ir/ipg
 * @see https://help.zibal.ir/platform/ for the refunds
 */
final class Zibal extends Driver implements ChecksStatus, Refunds
{
    public const REQUIRED = ['merchant'];

    private const CODES = [
        102 => Code::InvalidMerchant,
        103 => Code::MerchantInactive,
        104 => Code::InvalidMerchant,
        105 => Code::AmountOutOfRange,
        106 => Code::InvalidCallbackUrl,
        107 => Code::InvalidRequest,
        108 => Code::InvalidRequest,
        109 => Code::InvalidRequest,
        110 => Code::InvalidRequest,
        111 => Code::InvalidRequest,
        112 => Code::NotAllowed,
        113 => Code::AmountOutOfRange,
        114 => Code::InvalidRequest,
        115 => Code::InvalidIp,
        116 => Code::InvalidRequest,
        117 => Code::InvalidRequest,
        118 => Code::InvalidRequest,
        140 => Code::InvalidRequest,
        141 => Code::InvalidRequest,
        202 => Code::NotPaid,
        203 => Code::PaymentNotFound,
    ];

    private const ACCOUNT_CODES = [
        2 => Code::InvalidCredentials,
        3 => Code::InvalidCredentials,
        4 => Code::NotAllowed,
        6 => Code::InvalidRequest,
        7 => Code::InvalidIp,
        8 => Code::InvalidCredentials,
    ];

    private const REFUND_CODES = [
        1 => Code::PaymentNotFound,
        2 => Code::InvalidCredentials, // the access token or the account
        3 => Code::DuplicateOrder,
        4 => Code::DuplicateOrder,
        5 => Code::RefundNotAllowed,
        6 => Code::RefundExceedsPayment,
        7 => Code::RefundNotAllowed,
        8 => Code::RefundNotAllowed,
        9 => Code::InsufficientBalance,
        10 => Code::AmountOutOfRange,
        11 => Code::InsufficientBalance,
        14 => Code::InvalidCredentials,
        15 => Code::RefundNotAllowed, // at this hour
        16 => Code::RefundNotAllowed,
        17 => Code::AmountOutOfRange,
        18 => Code::RefundFailed,
        19 => Code::UnknownResult,
        20 => Code::RefundFailed,
        29 => Code::InsufficientBalance,
        500 => Code::UnknownResult,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'زیبال', Kind::Facilitator, Money::rial(1_000), Money::rial(4_000_000_000), payerChecks: [PayerCheck::NationalCode, PayerCheck::Mobile, PayerCheck::Cards]);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('request', self::payer($order->payer) + $order->extra + [
            'amount' => $order->amount->rials,
            'callbackUrl' => $order->callbackUrl,
            'orderId' => $order->id,
        ] + self::filled(['description' => $order->description, 'mobile' => $order->mobile()]));
        $payment->token = $res->text('trackId');
        $payment->redirectUrl = "https://gateway.zibal.ir/start/$payment->token";
    }

    /** @return array<string, mixed> */
    private static function payer(Payer $payer): array
    {
        return array_filter([
            'nationalCode' => $payer->nationalCode,
            'allowedCards' => $payer->cards,
            'checkMobileWithCard' => $payer->mobile !== '',
            'mobile' => $payer->mobile,
        ]);
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback === null) {
            // Verify calls a payment not paid whose customer is still at the
            // bank, so without a callback the status comes first.
            $status = $this->inquire($payment)->text('status');
            if ($status !== '1' && $status !== '2') {
                throw self::why($status);
            }
        } else {
            self::same($callback->get('trackId'), $payment->token, 'trackId');
            if ($callback->get('success') !== '1') {
                $status = $callback->get('status');

                throw $status === '1' || $status === '2' ? new PaymentException(Code::NotPaid, $status) : self::why($status);
            }
        }

        $res = $this->send('verify', ['trackId' => (int) $payment->token]);
        if ($payment->alreadyVerified = $res->text('result') === '201') {
            // The answer to a second verify has no details.
            $res = $this->inquire($payment);
            if ($res->text('status') !== '1') {
                throw new PaymentException(Code::InvalidState, $res->text('status'));
            }
        }
        $payment->took(Money::rial($res->int('amount')));
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('refNumber') ?: $payment->token;
        $payment->card = $res->text('cardNumber');
    }

    /** Why a payment of this status can't be verified. */
    private static function why(string $status): PaymentException
    {
        return new PaymentException(match ($status) {
            '-1' => Code::InProgress,
            '-2', '11' => Code::GatewayError,
            '3' => Code::Canceled,
            '15', '16', '18' => Code::InvalidState,
            default => $status >= 4 && $status <= 21 ? Code::NotPaid : Code::UnknownError,
        }, $status);
    }

    public function status(Payment $payment): void
    {
        $status = $this->inquire($payment)->text('status');
        $payment->status = match ($status) {
            '1' => Status::Paid,
            '2', '-1' => Status::Pending,
            '3' => Status::Canceled,
            '15' => Status::Refunded,
            '16' => Status::RefundPending,
            '18' => Status::Reversed,
            default => self::why($status)->reason === Code::NotPaid ? Status::Failed : throw self::why($status),
        };
    }

    /**
     * From the company's bank account that is connected to Zibal. A whole payment
     * is reversed when its bank still can, and that is at once.
     */
    public function refund(Payment $payment, Refund $refund): void
    {
        $res = $this->account('refund', [
            'trackId' => (int) $payment->token,
            'accountId' => $this->setting('account_id'),
            'amount' => $refund->amount->rials,
            'tryReverse' => $refund->amount->rials === $payment->amount->rials,
        ] + self::filled(['description' => $refund->reason]), self::REFUND_CODES);
        $refund->status = $res->true('data', 'reversed') ? Status::Refunded : Status::RefundPending;
        $refund->trackingCode = implode(',', array_map(static fn (Body $part): string => $part->text('refundId'), $res->list('data', 'split')));
    }

    /** Without a trackingCode, because its answer was lost, it takes the refunds of the payment when they are of this amount. */
    public function refundStatus(Payment $payment, Refund $refund): void
    {
        $asked = $refund->trackingCode === '' ? [['transactionTrackId' => (int) $payment->token]]
            : array_map(static fn (string $id): array => ['refundId' => $id], explode(',', $refund->trackingCode));
        $parts = [];
        foreach ($asked as $which) {
            $res = $this->account('refund/inquiry', $which, self::ACCOUNT_CODES);
            if ($res->true('reversed') || $res->true('data', 'reversed')) {
                $refund->status = Status::Refunded;

                return;
            }
            if (! $res->isList('data')) {
                throw new PaymentException(Code::UnknownError, '', 'the answer has no refunds');
            }
            array_push($parts, ...$res->list('data'));
        }
        if ($parts === []) {
            throw new PaymentException(Code::RefundNotFound);
        }
        if ($refund->trackingCode === '' && array_sum(array_map(static fn (Body $part): int => $part->int('amount'), $parts)) !== $refund->amount->rials) {
            throw new PaymentException(Code::UnknownResult, '', 'the payment has refunds of another amount');
        }
        $status = self::together(array_map(static fn (Body $part): Status => match ($part->text('status')) {
            '0', '1' => Status::Pending,
            '2' => Status::Paid,
            '3' => Status::Failed,
            default => Status::Unknown,
        }, $parts));
        $refund->status = match ($status) {
            Status::Paid => Status::Refunded,
            Status::Pending => Status::RefundPending,
            default => $status,
        };
        $refund->trackingCode = implode(',', array_map(static fn (Body $part): string => $part->text('refundId'), $parts));
    }

    /**
     * @param  array<string, mixed>  $body
     * @param  array<int, Code>  $codes
     */
    private function account(string $path, array $body, array $codes): Response
    {
        if ($this->setting('access_token') === '' || $this->setting('account_id') === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs Zibal's access_token and account_id");
        }
        $res = $this->client->send("https://api.zibal.ir/v1/account/$path", $body, headers: ['Authorization' => 'Bearer '.$this->setting('access_token')]);
        $result = $res->text('result');
        // 1 is a success, and in an error it is a payment that Zibal doesn't know.
        if (! $res->ok() || $result !== '1') {
            throw $res->failure($codes, $result, $res->text('message'));
        }

        return $res;
    }

    private function inquire(Payment $payment): Response
    {
        return $this->send('inquiry', ['trackId' => (int) $payment->token]);
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Response
    {
        $res = $this->client->send("https://gateway.zibal.ir/v1/$method", $body + ['merchant' => $this->setting('merchant')]);
        $result = $res->text('result');
        if ($result !== '100' && ($method !== 'verify' || $result !== '201')) {
            throw $res->failure(self::CODES, $result, $res->text('message'));
        }

        return $res;
    }
}
