<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * Where a postal code is.
 *
 * @implements Arrayable<string, mixed>
 */
final class Address implements Arrayable, JsonSerializable
{
    /** @param  string  $text  what comes after the city */
    public function __construct(
        public readonly string $province,
        public readonly string $city,
        public readonly string $text,
    ) {}

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'province' => $this->province,
            'city' => $this->city,
            'text' => $this->text,
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
