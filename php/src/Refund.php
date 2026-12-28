<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * Money on its way back to the customer. Save it like a Payment.
 */
final class Refund implements Data
{
    use Kept;

    /** @param  string  $id  the application's own id of the refund; give each refund a new one, and send the same refund again only with the same id */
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
}
