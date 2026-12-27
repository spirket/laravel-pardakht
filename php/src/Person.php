<?php

namespace Negahi\Pardakht;

/** What match() compares. Set only what must belong together. */
final class Person
{
    /**
     * @param  string  $mobile  09123456789
     * @param  string  $birthDate  in the Iranian calendar: 1370-01-31
     * @param  string  $companyId  the national ID of a company, which has 11 digits
     */
    public function __construct(
        public readonly string $nationalCode = '',
        public readonly string $mobile = '',
        public readonly string $card = '',
        public readonly string $iban = '',
        public readonly string $birthDate = '',
        public readonly string $firstName = '',
        public readonly string $lastName = '',
        public readonly string $companyId = '',
    ) {}

    /**
     * The names of the fields that are set, in the order of the constructor, such
     * as "nationalCode,mobile". A gateway chooses its service by it.
     */
    public function given(): string
    {
        return implode(',', array_keys(array_filter(get_object_vars($this), static fn (string $value): bool => $value !== '')));
    }
}
