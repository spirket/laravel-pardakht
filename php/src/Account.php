<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * A bank account.
 */
final class Account implements Data
{
    use Kept;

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

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['iban'],
            $data['bank'],
            $data['number'],
            $data['owners'],
            AccountState::tryFrom($data['state'] ?? ''),
        );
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
}
