<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * Who the civil registry has under a national code.
 *
 * @implements Arrayable<string, mixed>
 */
final class Identity implements Arrayable, JsonSerializable
{
    /** @param  string  $gender  male, female, or empty */
    public function __construct(
        public readonly string $firstName,
        public readonly string $lastName,
        public readonly string $fatherName,
        public readonly string $gender,
        public readonly bool $alive,
    ) {}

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

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
