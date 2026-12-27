<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Item;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Tara, which is paid with the customer's credit.
 *
 * This follows the packages that work with it.
 */
final class Tara extends Driver
{
    public const REQUIRED = ['username', 'password'];

    public const DEFAULTS = ['service_id' => '101', 'url' => 'https://pay.tara360.ir'];

    public function info(): Info
    {
        return new Info($this->name, 'تارا', Kind::PayLater);
    }

    /**
     * The items and the customer's mobile are required. Tara also asks for the
     * customer's IP, which $extra can have as "ip".
     */
    public function start(Order $order, Payment $payment): void
    {
        $items = array_map(static fn (Item $item): array => self::line($item->id, $item->name, $item->category, $item->count, $item->price), $order->items);
        if ($order->shipping->rials > 0) {
            $items[] = self::line('shipping', 'هزینه ارسال', '', 1, $order->shipping);
        }
        $body = $order->extra + [
            'ip' => 'UNKNOWN',
            'amount' => $order->amount->rials,
            'mobile' => $order->mobile(),
            'orderId' => $order->id,
            'callBackUrl' => $order->callbackUrl,
            'vat' => $order->tax->rials,
            'additionalData' => $order->description ?: $order->id,
            'serviceAmountList' => [['serviceId' => $this->setting('service_id') ?: '101', 'amount' => $order->amount->rials]],
            'taraInvoiceItemList' => $items,
        ];
        $payment->token = $this->send('getToken', $body)->text('token');
        $payment->meta = ['ip' => (string) $body['ip']];
        $payment->redirectUrl = $this->setting('url').'/pay/api/ipgPurchase';
        $payment->redirectFields = ['token' => $payment->token, 'username' => $this->setting('username')];
    }

    /** @return array<string, mixed> */
    private static function line(string $id, string $name, string $category, int $count, Money $price): array
    {
        return ['code' => $id, 'name' => $name, 'count' => $count, 'unit' => 5, 'fee' => $price->rials, 'group' => '1', 'groupTitle' => $category ?: 'کالاهای عمومی', 'data' => ''];
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            self::same($callback->get('token') ?: $payment->token, $payment->token, 'token');
            if ($callback->get('result') !== '0') {
                throw new PaymentException(Code::NotPaid, $callback->get('result'), $callback->get('desc'));
            }
        }
        $res = $this->send('purchaseVerify', ['ip' => $payment->meta['ip'] ?? '', 'token' => $payment->token]);
        if ($res->text('amount') !== '') {
            $payment->took(Money::rial($res->int('amount')));
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('rrn');
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $path, array $body): Response
    {
        $url = $this->setting('url');
        $res = $this->client->sendWithToken([$url, $this->setting('username')], $this->login(...), "$url/pay/api/$path", $body);
        if ($res->text('result') !== '0') {
            throw $res->failure([], $res->text('result'), $res->text('description'));
        }

        return $res;
    }

    /**
     * Tara doesn't tell how long a token lives, and a 401 brings a new one.
     *
     * @return array{string, int}
     */
    private function login(): array
    {
        $res = $this->client->send($this->setting('url').'/pay/api/v2/authenticate', ['username' => $this->setting('username'), 'password' => $this->setting('password')]);
        if ($res->text('accessToken') === '') {
            throw new PaymentException(Code::InvalidCredentials, $res->text('result'), $res->text('description'));
        }

        return [$res->text('accessToken'), 1800];
    }
}
