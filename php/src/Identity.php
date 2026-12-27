<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * Who the civil registry has under a national code.
 */
final class Identity implements Data
{
    use Kept;

    /** @param  string  $gender  male, female, or empty */
    public function __construct(
        public readonly string $firstName,
        public readonly string $lastName,
        public readonly string $fatherName,
        public readonly string $gender,
        public readonly bool $alive,
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['first_name'],
            $data['last_name'],
            $data['father_name'],
            $data['gender'],
            $data['alive'],
        );
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'first_name' => $this->firstName,
            'last_name' => $this->lastName,
            'father_name' => $this->fatherName,
            'gender' => $this->gender,
            'alive' => $this->alive,
        ];
    }
}
