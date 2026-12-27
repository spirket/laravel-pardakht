<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Status;

/**
 * Zarinpal.
 *
 * @see https://www.zarinpal.com/docs/paymentGateway/
 */
final class Zarinpal extends Driver implements ChecksStatus, Refunds, Reverses
{
    public const REQUIRED = ['merchant_id'];

    private const CODES = [
        -9 => Code::InvalidRequest,
        -10 => Code::InvalidMerchantOrIp,
        -11 => Code::MerchantInactive,
        -12 => Code::TooManyRequests,
        -13 => Code::NotAllowed,
        -14 => Code::InvalidCallbackUrl,
        -15 => Code::MerchantInactive,
        -16 => Code::NotAllowed,
        -17 => Code::NotAllowed,
        -18 => Code::NotAllowed,
        -19 => Code::NotAllowed,
        -40 => Code::InvalidRequest,
        -41 => Code::AmountOutOfRange,
        -50 => Code::AmountMismatch,
        -51 => Code::NotPaid,
        -52 => Code::GatewayError,
        -53 => Code::PaymentNotFound,
        -54 => Code::PaymentNotFound,
        -55 => Code::PaymentNotFound,
        -60 => Code::RefundNotAllowed,
        -61 => Code::InvalidState,
        -62 => Code::InvalidIp,
        -63 => Code::RefundExpired,
    ];

    private const FIND_SESSION = 'query Sessions($terminal_id: ID, $reference_id: String) { Session(terminal_id: $terminal_id, reference_id: $reference_id) { id } }';

    private const ADD_REFUND = 'mutation AddRefund($session_id: ID!, $amount: BigInteger!, $description: String, $method: InstantPayoutActionTypeEnum, $reason: RefundReasonEnum) { AddRefund(session_id: $session_id, amount: $amount, description: $description, method: $method, reason: $reason) { id timeline { refund_status } } }';

    public function info(): Info
    {
        return new Info($this->name, 'زرین‌پال', Kind::Facilitator, max: Money::toman(100_000_000), payerChecks: [PayerCheck::Card], hashesCards: true);
    }

    private function url(string $path): string
    {
        return ($this->settings['sandbox'] ?? false ? 'https://sandbox.zarinpal.com/pg/' : 'https://payment.zarinpal.com/pg/').$path;
    }

    public function start(Order $order, Payment $payment): void
    {
        $extra = $order->extra;
        if (isset($extra['metadata']) && $order->payer->card() !== '') {
            $extra['metadata'] = ['card_pan' => $order->payer->card()] + $extra['metadata'];
        }
        $data = $this->send('request', $extra + [
            'amount' => $order->amount->rials,
            'currency' => 'IRR',
            'description' => $order->description === '' ? $order->id : $order->description,
            'callback_url' => $order->callbackUrl,
            'metadata' => ['order_id' => $order->id] + self::filled(['mobile' => $order->mobile(), 'email' => $order->customer->email, 'card_pan' => $order->payer->card()]),
        ]);
        $payment->token = $data->text('authority');
        $payment->redirectUrl = $this->url("StartPay/$payment->token");
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback === null) {
            // Verify calls a payment failed whose customer is still at the bank,
            // so without a callback the status comes first.
            $status = $this->inquire($payment);
            if ($status === 'FAILED') {
                throw new PaymentException(Code::NotPaid, $status);
            }
            if ($status === 'IN_BANK') {
                throw new PaymentException(Code::InProgress, $status);
            }
        } else {
            self::same($callback->get('Authority'), $payment->token, 'Authority');
            if ($callback->get('Status') !== 'OK') {
                throw new PaymentException(Code::Canceled, $callback->get('Status'));
            }
        }

        $data = $this->send('verify', ['amount' => $payment->amount->rials, 'currency' => 'IRR', 'authority' => $payment->token]);
        $payment->status = Status::Paid;
        $payment->trackingCode = $data->text('ref_id');
        $payment->card = $data->text('card_pan');
        $payment->cardHash = $data->text('card_hash');
        $payment->alreadyVerified = $data->text('code') === '101';
    }

    /** Works for 30 minutes. The server's IP must be set in the Zarinpal panel. */
    public function reverse(Payment $payment): void
    {
        $this->send('reverse', ['authority' => $payment->token]);
        $payment->status = Status::Reversed;
    }

    public function status(Payment $payment): void
    {
        $status = $this->inquire($payment);
        $payment->status = match ($status) {
            'VERIFIED' => Status::Paid,
            'PAID', 'IN_BANK' => Status::Pending,
            'FAILED' => Status::Failed,
            'REVERSED' => Status::Reversed,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    /**
     * With the bank's next PAYA transfer. It works as in Zarinpal's own SDKs,
     * because its documentation has no page about refunds now.
     */
    public function refund(Payment $payment, Refund $refund): void
    {
        if ($this->settings['sandbox'] ?? false) {
            throw new PaymentException(Code::Unsupported, '', "Zarinpal's sandbox has no refunds");
        }
        if ($this->setting('access_token') === '' || $this->setting('terminal_id') === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs Zarinpal's access_token and terminal_id");
        }
        if ($payment->trackingCode === '') {
            throw new PaymentException(Code::InvalidState, '', 'the payment has no trackingCode, so it was not verified');
        }
        $sessions = $this->graph(self::FIND_SESSION, [
            'terminal_id' => $this->setting('terminal_id'),
            'reference_id' => $payment->trackingCode,
        ])->list('Session');
        if (count($sessions) !== 1) {
            throw new PaymentException(Code::PaymentNotFound, '', "the terminal doesn't have one payment with this trackingCode");
        }
        $added = $this->graph(self::ADD_REFUND, [
            'session_id' => $sessions[0]->text('id'),
            'amount' => $refund->amount->rials,
            'description' => $refund->reason === '' ? $refund->id : $refund->reason,
            'method' => 'PAYA',
            'reason' => 'CUSTOMER_REQUEST',
        ])->at('AddRefund');
        $refund->trackingCode = $added->text('id');
        $status = $added->text('timeline', 'refund_status');
        // The SDKs name no other status.
        if ($status !== 'PENDING') {
            throw new PaymentException(Code::UnknownResult, $status, "look for the refund in Zarinpal's panel");
        }
        $refund->status = Status::RefundPending;
    }

    /** Zarinpal doesn't say how to ask for it. */
    public function refundStatus(Payment $payment, Refund $refund): void
    {
        throw new PaymentException(Code::Unsupported, '', "look for the refund in Zarinpal's panel");
    }

    /**
     * What is under "data".
     *
     * @param  array<string, mixed>  $variables
     */
    private function graph(string $query, array $variables): Body
    {
        $res = $this->client->send(
            'https://next.zarinpal.com/api/v4/graphql/',
            ['query' => $query, 'variables' => $variables],
            headers: ['Authorization' => 'Bearer '.$this->setting('access_token')],
        );
        $errors = $res->list('errors');
        if ($res->ok() && $errors === []) {
            return $res->at('data');
        }
        $first = $errors[0] ?? new Body(null);

        throw $res->failure(
            ['UNAUTHORIZED' => Code::InvalidCredentials],
            $first->text('readable_code'),
            $first->text('fa_message') ?: $first->text('message'),
        );
    }

    private function inquire(Payment $payment): string
    {
        return $this->send('inquiry', ['authority' => $payment->token])->text('status');
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Body
    {
        $res = $this->client->send($this->url("v4/payment/$method.json"), $body + ['merchant_id' => $this->setting('merchant_id')]);
        $data = $res->at('data');
        if (in_array($data->text('code'), ['100', '101'], true)) {
            return $data;
        }
        // inquiry says "errors": {"authority": ["Invalid authority.", "-54"]}.
        $list = $res->list('errors', 'authority');
        $code = $list === [] ? ($res->text('errors', 'code') ?: $data->text('code')) : end($list)->text();

        throw $res->failure(self::CODES, $code, $res->text('errors', 'message') ?: $res->text('message') ?: $data->text('message'));
    }
}
