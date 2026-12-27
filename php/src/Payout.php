<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * Money from the shop's account to someone's IBAN. Save it before you send it and
 * after each change, like a Payment.
 *
 * @implements Arrayable<string, mixed>
 */
final class Payout implements Arrayable, JsonSerializable
{
    /**
     * @param  string  $id  the application's own id of the payout; never use one twice, also not after a payout that failed
     * @param  string  $reason  the gateway's code for what the money is for; Vandar needs one
     * @param  array<string, mixed>  $extra  fields that only one gateway knows; they are not saved
     * @param  string  $trackingCode  the gateway's number for the payout
     * @param  string  $reference  the bank's number, which the receiver can follow
     */
    public function __construct(
        public string $id,
        public string $gateway,
        public Money $amount,
        public string $iban,
        public string $reason = '',
        public string $description = '',
        public array $extra = [],
        public Status $status = Status::Pending,
        public string $trackingCode = '',
        public string $reference = '',
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            (string) $data['id'],
            $data['gateway'],
            Money::rial((int) $data['amount']),
            $data['iban'],
            $data['reason'] ?? '',
            $data['description'] ?? '',
            [],
            Status::from($data['status'] ?? 'pending'),
            $data['tracking_code'] ?? '',
            $data['reference'] ?? '',
        );
    }

    /** @return array<string, mixed> without what is empty */
    public function toArray(): array
    {
        return array_filter([
            'id' => $this->id,
            'gateway' => $this->gateway,
            'amount' => $this->amount->rials,
            'iban' => $this->iban,
            'reason' => $this->reason,
            'description' => $this->description,
            'status' => $this->status->value,
            'tracking_code' => $this->trackingCode,
            'reference' => $this->reference,
        ], static fn (mixed $value): bool => $value !== '');
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
