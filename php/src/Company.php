<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * What the companies' registry has under a national ID.
 */
final class Company implements Data
{
    use Kept;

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

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['national_id'],
            $data['name'],
            $data['type'],
            $data['register_number'],
            $data['register_date'],
            $data['postal_code'],
            $data['address'],
        );
    }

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
}
