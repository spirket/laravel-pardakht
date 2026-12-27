<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * A bank account.
 *
 * @implements Arrayable<string, mixed>
 */
final class Account implements Arrayable, JsonSerializable
{
    /** The bank's part of the IBAN, such as 012. It is the same whatever the gateway is. */
    public readonly string $bankCode;

    /**
     * @param  string  $bank  the bank as the gateway names it
     * @param  list<string>  $owners
     * @param  AccountState|null  $state  null when the gateway doesn't tell it
     */
    public function __construct(
        public readonly string $iban,
        public readonly string $bank,
        public readonly string $number,
        public readonly array $owners,
        public readonly ?AccountState $state,
    ) {
        $this->bankCode = substr($iban, 4, 3);
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'iban' => $this->iban,
            'bank_code' => $this->bankCode,
            'bank' => $this->bank,
            'number' => $this->number,
            'owners' => $this->owners,
            'state' => $this->state?->value,
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
