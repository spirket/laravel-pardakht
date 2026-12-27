<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Sepal.
 *
 * @see https://sepal.ir/docs
 */
final class Sepal extends Driver implements ChecksStatus
{
    public const REQUIRED = ['api_key'];

    /** Sepal's answers have no codes, only these messages. */
    private const MESSAGES = [
        'اطلاعات درگاه معتبر نیست' => Code::InvalidMerchant,
        'کلید وب سرویس معتبر نیست' => Code::InvalidMerchant,
        'حساب کاربری درگاه غیرفعال است' => Code::MerchantInactive,
        'ترمینال فعال برای این درگاه یافت نشد' => Code::MerchantInactive,
        'مبلغ کمتر از حداقل مجاز یا بیش از سقف مجاز است' => Code::AmountOutOfRange,
        'آدرس بازگشت درگاه با آدرس ثبت شده در سیستم مطابقت ندارد' => Code::InvalidCallbackUrl,
        'مقدار ip معتبر نیست' => Code::InvalidIp,
        'شماره پرداخت معتبر نیست' => Code::PaymentNotFound,
        'تراکنش پرداخت آنلاین یافت نشد' => Code::PaymentNotFound,
        'شماره فاکتور مطابقت ندارد' => Code::CallbackMismatch,
        'متاسفانه پرداخت تایید نشد' => Code::NotPaid,
    ];

    public function info(): Info
    {
        return new Info($this->name, 'سپال', Kind::Facilitator, Money::rial(100_000));
    }

    private function url(string $path): string
    {
        return 'https://payment.sepal.ir/api/v1/'.($this->settings['sandbox'] ?? false ? 'sandbox' : 'payment')."/$path/";
    }

    public function start(Order $order, Payment $payment): void
    {
        $customer = $order->customer;
        $res = $this->send('request', $order->extra + [
            'amount' => $order->amount->rials,
            'callbackUrl' => $order->callbackUrl,
            'callbackMethod' => 'get',
            'invoiceNumber' => $order->id,
        ] + self::filled(['payerName' => $customer->name, 'payerMobile' => $customer->mobile, 'payerEmail' => $customer->email, 'description' => $order->description]));
        $payment->token = $res->text('paymentNumber');
        $payment->redirectUrl = $this->url($payment->token);
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback === null) {
            // Without a callback the customer may still be at the bank, which
            // verify doesn't tell.
            $item = $this->send('state', ['paymentNumber' => $payment->token])->at('item');
            $code = match ($item->text('state')) {
                '2', '12' => Code::InProgress,
                '3' => Code::NotPaid,
                '4' => Code::Canceled,
                '9' => Code::VerifyExpired,
                default => null,
            };
            if ($code !== null) {
                throw new PaymentException($code, $item->text('state'), $item->text('stateLabel'));
            }
        } else {
            self::same($callback->get('paymentNumber'), $payment->token, 'paymentNumber');
            if ($callback->get('status') !== '1') {
                throw new PaymentException(Code::NotPaid, $callback->get('status'));
            }
        }

        $res = $this->send('verify', ['paymentNumber' => $payment->token, 'invoiceNumber' => $payment->id]);
        $payment->took(Money::rial($res->int('amount')));
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('referenceNumber');
        $payment->card = $res->text('cardNumber');
        $payment->alreadyVerified = $res->true('alreadyVerified');
    }

    public function status(Payment $payment): void
    {
        $item = $this->send('state', ['paymentNumber' => $payment->token])->at('item');
        $payment->status = match ($item->text('state')) {
            '1' => Status::Paid,
            '2', '12', '13' => Status::Pending,
            '3', '9' => Status::Failed,
            '4' => Status::Canceled,
            '7' => Status::Reversed,
            '5', '6', '8', '10', '11' => Status::Unknown,
            default => throw new PaymentException(Code::UnknownError, $item->text('state'), $item->text('stateLabel')),
        };
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $method, array $body): Response
    {
        $res = $this->client->send($this->url($method), $body + ['apiKey' => $this->setting('api_key')]);
        if (! $res->true('status')) {
            $message = trim($res->text('message'));

            throw isset(self::MESSAGES[$message]) ? new PaymentException(self::MESSAGES[$message], '', $message) : $res->failure([], '', $message);
        }

        return $res;
    }
}
