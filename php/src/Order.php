<?php

namespace Negahi\Pardakht;

/** What the customer pays for. */
final class Order
{
    public readonly Money $discount;

    public readonly Money $tax;

    public readonly Money $shipping;

    /**
     * @param  string  $id  the application's own id of the payment; use a new one for each try
     * @param  string|null  $gateway  its name in the config, or null for the default one
     * @param  list<string>  $fallback  the gateways to try when that one can't start the payment
     * @param  list<Item>  $items  what credit services need; with them, amount is their total
     * @param  array<string, mixed>  $extra  fields that only this gateway has, sent as they are
     */
    public function __construct(
        public readonly string $id,
        public readonly Money $amount,
        public readonly string $callbackUrl = '',
        public readonly string $description = '',
        public readonly ?string $gateway = null,
        public readonly array $fallback = [],
        public readonly Customer $customer = new Customer,
        public readonly array $items = [],
        ?Money $discount = null,
        ?Money $tax = null,
        ?Money $shipping = null,
        public readonly array $extra = [],
    ) {
        $this->discount = $discount ?? Money::rial(0);
        $this->tax = $tax ?? Money::rial(0);
        $this->shipping = $shipping ?? Money::rial(0);
    }

    /** The price of the items with tax and shipping, before the discount. */
    public function itemsTotal(): Money
    {
        $total = $this->tax->rials + $this->shipping->rials;
        foreach ($this->items as $item) {
            $total += $item->price->rials * $item->count;
        }

        return Money::rial($total);
    }

    /** @throws PaymentException */
    public function check(bool $needsCallback = true): void
    {
        $wrong = match (true) {
            $this->id === '' => 'the order has no id',
            $this->amount->rials <= 0 => 'the amount must be more than zero',
            $needsCallback && $this->callbackUrl === '' => 'the order has no callbackUrl',
            $this->items !== [] && $this->itemsTotal()->rials - $this->discount->rials !== $this->amount->rials => 'the amount is not the total of the items, tax, and shipping less the discount',
            default => null,
        };
        if ($wrong !== null) {
            throw new PaymentException(Code::InvalidRequest, '', $wrong);
        }
    }
}
