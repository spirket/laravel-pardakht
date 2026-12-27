<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * Where a postal code is.
 */
final class Address implements Data
{
    use Kept;

    /** @param  string  $text  what comes after the city */
    public function __construct(
        public readonly string $province,
        public readonly string $city,
        public readonly string $text,
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['province'],
            $data['city'],
            $data['text'],
        );
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'province' => $this->province,
            'city' => $this->city,
            'text' => $this->text,
        ];
    }
}
