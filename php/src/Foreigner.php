<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * Who has a FIDA code, the number of foreigners in Iran.
 */
final class Foreigner implements Data
{
    use Kept;

    /**
     * @param  string  $birthDate  as the gateway writes it
     * @param  string  $gender  male, female, or empty
     */
    public function __construct(
        public readonly string $firstName,
        public readonly string $lastName,
        public readonly string $fatherName,
        public readonly string $birthDate,
        public readonly string $gender,
        public readonly string $nationality,
        public readonly string $province,
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['first_name'],
            $data['last_name'],
            $data['father_name'],
            $data['birth_date'],
            $data['gender'],
            $data['nationality'],
            $data['province'],
        );
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'first_name' => $this->firstName,
            'last_name' => $this->lastName,
            'father_name' => $this->fatherName,
            'birth_date' => $this->birthDate,
            'gender' => $this->gender,
            'nationality' => $this->nationality,
            'province' => $this->province,
        ];
    }
}
