<?php

namespace Negahi\Pardakht;

/** One line of the cart. The price is of one piece. */
final class Item
{
    public function __construct(
        public readonly string $id,
        public readonly string $name,
        public readonly Money $price,
        public readonly int $count = 1,
        public readonly string $category = '',
        public readonly string $brand = '',
        public readonly ItemKind $kind = ItemKind::Durable,
    ) {}
}
