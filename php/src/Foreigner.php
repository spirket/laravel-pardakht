<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * Who has a FIDA code, the number of foreigners in Iran.
 *
 * @implements Arrayable<string, mixed>
 */
final class Foreigner implements Arrayable, JsonSerializable
{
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

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
