<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksEligibility;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Contracts\Settles;
use Negahi\Pardakht\Contracts\Updates;
use Negahi\Pardakht\Eligibility;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Item;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Status;

/**
 * TorobPay, which is paid in installments.
 *
 * @see https://storage.torobpay.com/backend/cpg_documents/TorobPayCPG.pdf
 */
final class TorobPay extends Driver implements ChecksEligibility, ChecksStatus, Refunds, Settles, Updates
{
    public const REQUIRED = ['client_id', 'client_secret', 'username', 'password'];

    public const DEFAULTS = ['url' => 'https://cpg.torobpay.com'];

    // TorobPay uses one number for several things, so each call has its own codes.
    private const LOGIN_CODES = [
        1000 => Code::InvalidCredentials,
        1011 => Code::InvalidCredentials,
        1017 => Code::InvalidMerchant,
        1023 => Code::InvalidCredentials,
        1099 => Code::MerchantInactive,
    ];

    private const START_CODES = [
        1000 => Code::InvalidCredentials,
        1003 => Code::InvalidRequest,
        1011 => Code::GatewayError,
        1099 => Code::MerchantInactive,
    ];

    private const ELIGIBLE_CODES = [
        1011 => Code::AmountOutOfRange,
        1099 => Code::MerchantInactive,
    ];

    private const PAYMENT_CODES = [
        1000 => Code::InvalidCredentials,
        1003 => Code::InvalidRequest,
        1005 => Code::PaymentNotFound,
        1007 => Code::PaymentNotFound,
        1016 => Code::NotAllowed,
        1048 => Code::PaymentNotFound,
        1053 => Code::InvalidState,
        1099 => Code::MerchantInactive,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'ترب‌پی', Kind::PayLater, Money::rial(200_000), Money::rial(1_000_000_000));
    }

    public function eligible(Money $amount): Eligibility
    {
        $res = $this->send(self::ELIGIBLE_CODES, 'GET', "offer/v1/eligible?amount=$amount->rials");

        return new Eligibility($res->true('eligible'), $res->text('title_message'), $res->text('description'));
    }

    /** The items and all of the customer but the email are required. */
    public function start(Order $order, Payment $payment): void
    {
        $customer = $order->customer;
        $res = $this->send(self::START_CODES, 'POST', 'payment/v1/token', $order->extra + self::cart($order) + [
            'mobile' => $order->mobile(),
            'returnURL' => $order->callbackUrl,
            'transactionId' => $order->id,
            'address' => $customer->address,
            'postalCode' => $customer->postalCode,
            'customer_full_name' => $customer->name,
            'city' => $customer->city,
            'province' => $customer->province,
            'registration_phone_number' => $order->mobile(),
        ]);
        $payment->token = $res->text('paymentToken');
        $payment->redirectUrl = $res->text('paymentPageUrl');
    }

    /** @return array<string, mixed> the fields that a new and an updated payment share */
    private static function cart(Order $order): array
    {
        return [
            'amount' => $order->amount->rials,
            'discountAmount' => $order->discount->rials,
            'paymentMethodTypeDto' => 'ONLINE_CREDIT',
            'cartList' => [[
                'cartId' => $order->id,
                'totalAmount' => $order->itemsTotal()->rials,
                'taxAmount' => $order->tax->rials,
                'isTaxIncluded' => true,
                'shippingAmount' => $order->shipping->rials,
                'isShipmentIncluded' => true,
                'cartItems' => array_map(static fn (Item $item): array => [
                    'id' => $item->id,
                    'name' => $item->name,
                    'category' => $item->category,
                    'count' => $item->count,
                    'amount' => $item->price->rials,
                ], $order->items),
            ]],
        ];
    }

    /**
     * Works for 10 minutes. TorobPay's answer has no amount and a second verify
     * is an error there, so the status comes first and tells both.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('transactionId'), $payment->id, 'transactionId');
            if ($callback->get('state') !== 'OK') {
                throw new PaymentException(Code::NotPaid, $callback->get('state'));
            }
        }
        $res = $this->inquire($payment);
        if ($res->text('transactionId') !== $payment->id) {
            throw new PaymentException(Code::CallbackMismatch, '', 'the token is of another payment');
        }
        $status = $res->text('status');
        self::sameAmount($res->int('amount'), $payment, $status === 'VERIFY' || $status === 'SETTLE');
        if ($status === 'REVERT') {
            throw new PaymentException(Code::NotPaid, $status);
        }
        $payment->alreadyVerified = $status === 'VERIFY' || $status === 'SETTLE';
        if (! $payment->alreadyVerified) {
            $res = $this->send(self::PAYMENT_CODES, 'POST', 'payment/v1/verify', self::token($payment));
        }
        $payment->status = $status === 'SETTLE' ? Status::Paid : Status::Verified;
        $payment->trackingCode = $res->text('transactionId');
    }

    /** TorobPay does it by itself after 10 minutes, and calling it again is no error here. */
    public function settle(Payment $payment): void
    {
        try {
            $this->send(self::PAYMENT_CODES, 'POST', 'payment/v1/settle', self::token($payment));
        } catch (PaymentException $e) {
            if ($e->reason !== Code::InvalidState || $this->inquire($payment)->text('status') !== 'SETTLE') {
                throw $e;
            }
        }
        $payment->status = Status::Paid;
    }

    /** Cancels the whole payment. For a part of it, use update. */
    public function refund(Payment $payment, Refund $refund): void
    {
        if (! $refund->amount->equals($payment->amount)) {
            throw new PaymentException(Code::Unsupported, '', 'TorobPay refunds only a whole payment; use update for a part');
        }
        $res = $this->send(self::PAYMENT_CODES, 'POST', 'payment/v1/cancel', self::token($payment));
        $refund->status = Status::RefundPending;
        $refund->trackingCode = $res->text('transactionId');
    }

    public function refundStatus(Payment $payment, Refund $refund): void
    {
        $status = $this->inquire($payment)->text('status');
        $refund->status = match ($status) {
            'REVERT' => Status::Refunded,
            'PENDING', 'VERIFY', 'SETTLE' => throw new PaymentException(Code::RefundNotFound, '', 'the payment is not canceled'),
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    /** Works for a settled payment that had no discount. */
    public function update(Payment $payment, Order $order): void
    {
        $this->send(self::PAYMENT_CODES, 'POST', 'payment/v1/update', $order->extra + self::cart($order) + self::token($payment));
    }

    public function status(Payment $payment): void
    {
        $status = $this->inquire($payment)->text('status');
        $payment->status = match ($status) {
            'PENDING' => Status::Pending,
            'VERIFY' => Status::Verified,
            'SETTLE' => Status::Paid,
            // The same word is for a payment that failed and one that was canceled.
            'REVERT' => $payment->paid() || $payment->status === Status::RefundPending ? Status::Refunded : Status::Failed,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    private function inquire(Payment $payment): Body
    {
        return $this->send(self::PAYMENT_CODES, 'GET', 'payment/v1/status?paymentToken='.urlencode($payment->token));
    }

    /** @return array<string, mixed> */
    private static function token(Payment $payment): array
    {
        return ['paymentToken' => $payment->token];
    }

    /**
     * @param  array<array-key, Code>  $codes
     * @param  array<string, mixed>|null  $body
     */
    private function send(array $codes, string $method, string $path, ?array $body = null): Body
    {
        $url = $this->setting('url');
        $res = $this->client->sendWithToken([$url, $this->setting('client_id'), $this->setting('username')], $this->login(...), "$url/api/online/$path", $body, method: $method);
        if (! $res->true('successful')) {
            throw $res->failure($codes, $res->text('error', 'code'), $res->text('error', 'message'));
        }

        return $res->at('response');
    }

    /** @return array{string, int} */
    private function login(): array
    {
        $res = $this->client->send(
            $this->setting('url').'/api/online/v1/oauth/token',
            ['username' => $this->setting('username'), 'password' => $this->setting('password')],
            headers: ['Authorization' => 'Basic '.base64_encode($this->setting('client_id').':'.$this->setting('client_secret'))],
        );
        $token = $res->text('access_token') ?: $res->text('response', 'access_token');
        if ($token === '') {
            throw $res->failure(self::LOGIN_CODES, $res->text('error', 'code'), $res->text('error', 'message'));
        }

        return [$token, 3600];
    }
}
