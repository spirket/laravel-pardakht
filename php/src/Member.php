<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * One of a company's board. The dates are as the gateway writes them.
 *
 * @implements Arrayable<string, mixed>
 */
final class Member implements Arrayable, JsonSerializable
{
    /** @param  string  $nationalCode  empty when the gateway doesn't tell it */
    public function __construct(
        public readonly string $name,
        public readonly string $nationalCode,
        public readonly string $position,
        public readonly string $startDate,
        public readonly string $endDate,
    ) {}

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'name' => $this->name,
            'national_code' => $this->nationalCode,
            'position' => $this->position,
            'start_date' => $this->startDate,
            'end_date' => $this->endDate,
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
