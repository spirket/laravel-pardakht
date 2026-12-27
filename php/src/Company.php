<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * What the companies' registry has under a national ID.
 *
 * @implements Arrayable<string, mixed>
 */
final class Company implements Arrayable, JsonSerializable
{
    /** @param  string  $registerDate  as the gateway writes it */
    public function __construct(
        public readonly string $nationalId,
        public readonly string $name,
        public readonly string $type,
        public readonly string $registerNumber,
        public readonly string $registerDate,
        public readonly string $postalCode,
        public readonly string $address,
    ) {}

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'national_id' => $this->nationalId,
            'name' => $this->name,
            'type' => $this->type,
            'register_number' => $this->registerNumber,
            'register_date' => $this->registerDate,
            'postal_code' => $this->postalCode,
            'address' => $this->address,
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
