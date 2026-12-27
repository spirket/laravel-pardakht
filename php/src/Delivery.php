<?php

namespace Negahi\Pardakht;

use DateTimeImmutable;
use DateTimeInterface;

/** What the shop sent to the customer. */
final class Delivery
{
    /** @param  list<string>  $products */
    public function __construct(
        public readonly string $invoice,
        public readonly array $products = [],
        public readonly DateTimeInterface $at = new DateTimeImmutable,
    ) {}
}
