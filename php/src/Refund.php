<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * Money on its way back to the customer. Save it like a Payment.
 *
 * @implements Arrayable<string, mixed>
 */
final class Refund implements Arrayable, JsonSerializable
{
    /** @param  string  $id  the application's own id of the refund; send it again with the same id when its answer was lost */
    public function __construct(
        public string $id,
        public Money $amount,
        public string $reason = '',
        public Status $status = Status::Pending,
        public string $trackingCode = '',
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            (string) $data['id'],
            Money::rial((int) $data['amount']),
            $data['reason'] ?? '',
            Status::from($data['status'] ?? 'pending'),
            $data['tracking_code'] ?? '',
        );
    }

    /** @return array<string, mixed> without what is empty */
    public function toArray(): array
    {
        return array_filter([
            'id' => $this->id,
            'amount' => $this->amount->rials,
            'reason' => $this->reason,
            'status' => $this->status->value,
            'tracking_code' => $this->trackingCode,
        ], static fn (mixed $value): bool => $value !== '');
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
