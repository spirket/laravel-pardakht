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
 * Etebarino, which is paid in installments.
 *
 * This follows the packages that work with it.
 */
final class Etebarino extends Driver
{
    public const REQUIRED = ['merchant_code', 'terminal_code', 'username', 'password'];

    public function info(): Info
    {
        return new Info($this->name, 'اعتبارینو', Kind::PayLater);
    }

    /** An item's category is the product group that Etebarino gave the shop. */
    public function start(Order $order, Payment $payment): void
    {
        $res = $this->send('request-payment', $order->extra + [
            'merchantRefCode' => self::number($order->id),
            'description' => $order->description,
            'returnUrl' => $order->callbackUrl,
            'paymentItems' => self::lines($order),
        ]);
        // The answer is the token itself, with or without quotes.
        $payment->token = $res->text() ?: $res->text('token');
        if ($payment->token === '' && ! in_array($res->raw[0] ?? '', ['{', '['], true)) {
            $payment->token = trim($res->raw);
        }
        if ($payment->token === '') {
            throw $res->failure([], '', $res->text('message'));
        }
        $payment->redirectUrl = 'https://panel.etebarino.com/gateway/public/ipg?token='.urlencode($payment->token);
    }

    /**
     * What the customer pays for. Etebarino takes their total, so they are one
     * line when the items alone are not the amount.
     *
     * @return list<array<string, mixed>>
     */
    private static function lines(Order $order): array
    {
        $lines = array_map(static fn (Item $item): array => [
            'productGroup' => $item->category,
            'amount' => $item->price->rials * $item->count,
            'description' => $item->name,
        ], $order->items);

        return array_sum(array_column($lines, 'amount')) === $order->amount->rials
            ? $lines
            : [['productGroup' => $order->items[0]->category ?? '', 'amount' => $order->amount->rials, 'description' => $order->description]];
    }

    /** Asks for the money, with the receipt that only the callback has. */
    public function verify(Payment $payment, ?Callback $callback): void
    {
        if ($callback !== null) {
            $result = $callback->get('result');
            match (strtolower($result)) {
                '', 'ok' => null,
                'canceled_by_user' => throw new PaymentException(Code::Canceled, $result),
                default => throw new PaymentException(Code::NotPaid, $result),
            };
            $id = (string) self::number($payment->id);
            self::same($callback->get('merchantRefCode') ?: $id, $id, 'merchantRefCode');
            $receipt = $callback->get('referenceCode');
            if ($receipt === '') {
                throw new PaymentException(Code::NotPaid, '', 'the callback has no referenceCode');
            }
            $this->client->claim($payment, $receipt);
            $payment->reference = $receipt;
        }
        if ($payment->reference === '') {
            throw new PaymentException(Code::InProgress, '', 'only the callback has the receipt');
        }
        $this->send('verify-payment', ['merchantRefCode' => self::number($payment->id), 'referenceCode' => $payment->reference]);
        $payment->status = Status::Paid;
        $payment->trackingCode = $payment->reference;
    }

    /** @param  array<string, mixed>  $body */
    private function send(string $path, array $body): Response
    {
        $res = $this->client->send("https://api.etebarino.com/public/merchant/$path", $body + [
            'merchantCode' => $this->setting('merchant_code'),
            'terminalCode' => $this->setting('terminal_code'),
            'terminalUser' => $this->setting('username'),
            'terminalPass' => $this->setting('password'),
        ]);
        if (! $res->ok()) {
            throw $res->failure([], '', $res->text('message'));
        }

        return $res;
    }
}
