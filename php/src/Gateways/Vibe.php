<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Callback;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Info;
use Negahi\Pardakht\Item;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * Vibe, which is paid in installments.
 *
 * This follows the packages that work with it.
 */
final class Vibe extends Driver
{
    public const REQUIRED = ['api_key'];

    public function info(): Info
    {
        return new Info($this->name, 'وایب', Kind::PayLater);
    }

    /** The items are required. */
    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('', $order->extra + [
            'order_id' => $order->id,
            'cart_amount' => $order->amount->rials,
            'callback_url' => $order->callbackUrl,
            'data' => [
                'goods_amount' => $order->amount->rials - $order->tax->rials,
                'tax' => $order->tax->rials,
                'items' => array_map(static fn (Item $item): array => [
                    'id' => $item->id,
                    'name' => $item->name,
                    'price' => $item->price->rials,
                    'quantity' => $item->count,
                    'discount' => 0,
                    'category' => $item->category,
                ], $order->items),
            ],
        ]);
        $payment->token = $order->id;
        $payment->redirectUrl = $res->text('payment_url') ?: throw self::failed($res);
    }

    /** Vibe's answer has no amount: it is the one that the order was registered with. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null && $callback->get('result') !== 'OK') {
            throw new PaymentException(Code::NotPaid, $callback->get('result'));
        }
        $res = $this->send('verify', ['order_id' => $payment->id, 'ref_id' => $callback?->get('ref_id') ?: $payment->id]);
        if (! $res->true('status') && ! in_array($res->text('status'), ['1', 'OK'], true)) {
            throw self::failed($res);
        }
        if ($res->text('order_id') !== $payment->id) {
            throw new PaymentException(Code::CallbackMismatch, '', 'the answer has another order_id');
        }
        $payment->status = Status::Paid;
        $payment->trackingCode = $res->text('ref_id') ?: $payment->id;
    }

    private static function failed(Response $res): PaymentException
    {
        return $res->failure([], $res->text('code'), $res->text('message'));
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $path, array $body): Response
    {
        return $this->client->send("https://credit.vibe.ir/merchants/api/v1/orders/$path", $body, headers: ['X-API-Key' => $this->setting('api_key')]);
    }
}
