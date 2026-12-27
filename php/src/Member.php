<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * One of a company's board. The dates are as the gateway writes them.
 */
final class Member implements Data
{
    use Kept;

    /** @param  string  $nationalCode  empty when the gateway doesn't tell it */
    public function __construct(
        public readonly string $name,
        public readonly string $nationalCode,
        public readonly string $position,
        public readonly string $startDate,
        public readonly string $endDate,
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['name'],
            $data['national_code'],
            $data['position'],
            $data['start_date'],
            $data['end_date'],
        );
    }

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
}
