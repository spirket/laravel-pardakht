<?php

namespace Negahi\Pardakht;

/** The buyer. Credit services need most of it; the others need nothing. */
final class Customer
{
    public function __construct(
        public readonly string $name = '',
        public readonly string $mobile = '',
        public readonly string $email = '',
        public readonly string $province = '',
        public readonly string $city = '',
        public readonly string $address = '',
        public readonly string $postalCode = '',
    ) {}
}
