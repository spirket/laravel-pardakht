<?php

namespace Negahi\Pardakht;

/** Whether a service takes an amount, and its words about it for the customer. */
final class Eligibility
{
    public function __construct(
        public readonly bool $eligible,
        public readonly string $title = '',
        public readonly string $description = '',
    ) {}
}
