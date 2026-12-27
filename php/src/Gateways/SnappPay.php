<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Body;
use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksEligibility;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Contracts\Reverses;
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
 * SnappPay, which is paid in installments.
 *
 * It gives its documentation only to its shops, so this follows the packages
 * that work with it.
 */
final class SnappPay extends Driver implements ChecksEligibility, ChecksStatus, Refunds, Reverses, Settles, Updates
{
    public const REQUIRED = ['client_id', 'client_secret', 'username', 'password'];

    public const DEFAULTS = ['url' => 'https://api.snapppay.ir'];

    public function info(): Info
    {
        return new Info($this->name, 'اسنپ‌پی', Kind::PayLater);
    }

    public function eligible(Money $amount): Eligibility
    {
        $res = $this->send('GET', "offer/v1/eligible?amount=$amount->rials");

        return new Eligibility($res->true('eligible'), $res->text('title_message'), $res->text('description'));
    }

    /** The items and the customer's mobile are required. */
    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('POST', 'payment/v1/token', $order->extra + self::cart($order) + [
            'mobile' => (string) preg_replace('/^0/', '+98', $order->mobile()),
            'returnURL' => $order->callbackUrl,
            'transactionId' => $order->id,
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
            'externalSourceAmount' => 0,
            'paymentMethodTypeDto' => 'INSTALLMENT',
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
                    'commissionType' => 100,
                ], $order->items),
            ]],
        ];
    }

    /**
     * The status comes first, because it tells whether an earlier verify, whose
     * answer was lost, did it.
     */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('transactionId'), $payment->id, 'transactionId');
            if ($callback->get('state') !== 'OK') {
                throw new PaymentException(Code::NotPaid, $callback->get('state'));
            }
        }
        $status = $this->inquire($payment);
        $payment->trackingCode = $payment->id;
        if ($status === Status::Verified || $status === Status::Paid) {
            [$payment->status, $payment->alreadyVerified] = [$status, true];

            return;
        }
        if ($status !== Status::Pending) {
            throw new PaymentException(Code::NotPaid, $status->value);
        }
        $this->send('POST', 'payment/v1/verify', self::token($payment));
        $payment->status = Status::Verified;
    }

    /** Calling it again is no error. */
    public function settle(Payment $payment): void
    {
        try {
            $this->send('POST', 'payment/v1/settle', self::token($payment));
        } catch (PaymentException $e) {
            try {
                $status = $this->inquire($payment);
            } catch (PaymentException) {
                throw $e;
            }
            if ($status !== Status::Paid) {
                throw $e;
            }
        }
        $payment->status = Status::Paid;
    }

    /** Works before the payment is settled. */
    public function reverse(Payment $payment): void
    {
        $this->send('POST', 'payment/v1/revert', self::token($payment));
        $payment->status = Status::Reversed;
    }

    /** Cancels the whole settled payment. For a part of it, use update. */
    public function refund(Payment $payment, Refund $refund): void
    {
        if (! $refund->amount->equals($payment->amount)) {
            throw new PaymentException(Code::Unsupported, '', 'SnappPay refunds only a whole payment; use update for a part');
        }
        $res = $this->send('POST', 'payment/v1/cancel', self::token($payment));
        $refund->status = Status::RefundPending;
        $refund->trackingCode = $res->text('transactionId');
    }

    public function refundStatus(Payment $payment, Refund $refund): void
    {
        if ($this->inquire($payment) !== Status::Refunded) {
            throw new PaymentException(Code::RefundNotFound, '', 'the payment is not canceled');
        }
        $refund->status = Status::Refunded;
    }

    /** Lowers a settled payment. */
    public function update(Payment $payment, Order $order): void
    {
        $this->send('POST', 'payment/v1/update', $order->extra + self::cart($order) + self::token($payment));
    }

    public function status(Payment $payment): void
    {
        $payment->status = $this->inquire($payment);
    }

    private function inquire(Payment $payment): Status
    {
        $status = $this->send('GET', 'payment/v1/status?paymentToken='.urlencode($payment->token))->text('status');

        return match ($status) {
            'PENDING' => Status::Pending,
            'VERIFY' => Status::Verified,
            'SETTLE' => Status::Paid,
            'REVERT' => Status::Reversed,
            'CANCEL' => Status::Refunded,
            'FAILED' => Status::Failed,
            default => throw new PaymentException(Code::UnknownError, $status),
        };
    }

    /** @return array<string, mixed> */
    private static function token(Payment $payment): array
    {
        return ['paymentToken' => $payment->token];
    }

    /** @param  array<string, mixed>|null  $body */
    private function send(string $method, string $path, ?array $body = null): Body
    {
        $url = $this->setting('url');
        $res = $this->client->sendWithToken([$url, $this->setting('client_id'), $this->setting('username')], $this->login(...), "$url/api/online/$path", $body, method: $method);
        if (! $res->true('successful')) {
            throw $res->failure([], $res->text('errorData', 'errorCode'), $res->text('errorData', 'message'));
        }

        return $res->at('response');
    }

    /** @return array{string, int} */
    private function login(): array
    {
        $res = $this->client->send(
            $this->setting('url').'/api/online/v1/oauth/token',
            form: ['grant_type' => 'password', 'scope' => 'online-merchant', 'username' => $this->setting('username'), 'password' => $this->setting('password')],
            headers: ['Authorization' => 'Basic '.base64_encode($this->setting('client_id').':'.$this->setting('client_secret'))],
        );
        if ($res->text('access_token') === '') {
            throw new PaymentException(Code::InvalidCredentials, $res->text('error'), $res->text('error_description'));
        }

        return [$res->text('access_token'), $res->int('expires_in')];
    }
}
