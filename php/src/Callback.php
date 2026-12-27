<?php

namespace Negahi\Pardakht;

/** What the gateway sent with the customer. What is missing reads as empty. */
final class Callback
{
    /** @param  array<array-key, mixed>  $fields */
    public function __construct(public readonly array $fields) {}

    public function get(string $name): string
    {
        $value = $this->fields[$name] ?? '';

        return is_scalar($value) ? (string) $value : '';
    }
}
