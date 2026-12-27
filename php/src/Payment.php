<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * One payment, whatever its gateway is. Save toArray() when it starts and after
 * each change, for example in a JSON column, and give fromArray() to the next
 * action.
 *
 * @implements Arrayable<string, mixed>
 */
final class Payment implements Arrayable, JsonSerializable
{
    /**
     * @param  string  $token  the gateway's name for the payment before it is paid
     * @param  string  $trackingCode  the gateway's number for the paid payment, which the customer gives to support
     * @param  string  $reference  the bank's own number, where the gateway tells it
     * @param  string  $card  the customer's card, with the middle digits hidden
     * @param  array<string, string>  $meta  what the gateway needs in later requests
     * @param  string  $redirectUrl  where the customer pays; with $redirectFields, the browser must post them there
     * @param  array<string, string>  $redirectFields
     * @param  bool  $alreadyVerified  an earlier call verified the payment; whether the order was delivered after it is something only the order knows
     */
    public function __construct(
        public string $id,
        public string $gateway,
        public Money $amount,
        public Status $status = Status::Pending,
        public string $token = '',
        public string $trackingCode = '',
        public string $reference = '',
        public string $card = '',
        public array $meta = [],
        public string $redirectUrl = '',
        public array $redirectFields = [],
        public bool $alreadyVerified = false,
    ) {}

    /** Whether the money is certain. */
    public function paid(): bool
    {
        return $this->status === Status::Verified || $this->status === Status::Paid;
    }

    /**
     * For a gateway that tells the amount only after it took the money. Another
     * amount needs a person to look, so the payment is neither paid nor failed.
     *
     * @throws PaymentException
     */
    public function took(Money $amount): void
    {
        if (! $amount->equals($this->amount)) {
            throw new PaymentException(Code::AmountMismatch, '', "the gateway took $amount", Status::Unknown);
        }
    }

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            id: (string) $data['id'],
            gateway: $data['gateway'],
            amount: Money::rial((int) $data['amount']),
            status: Status::from($data['status'] ?? 'pending'),
            token: $data['token'] ?? '',
            trackingCode: $data['tracking_code'] ?? '',
            reference: $data['reference'] ?? '',
            card: $data['card'] ?? '',
            meta: $data['meta'] ?? [],
            redirectUrl: $data['redirect_url'] ?? '',
            redirectFields: $data['redirect_fields'] ?? [],
            alreadyVerified: $data['already_verified'] ?? false,
        );
    }

    /** @return array<string, mixed> without what is empty */
    public function toArray(): array
    {
        return array_filter([
            'id' => $this->id,
            'gateway' => $this->gateway,
            'status' => $this->status->value,
            'amount' => $this->amount->rials,
            'token' => $this->token,
            'tracking_code' => $this->trackingCode,
            'reference' => $this->reference,
            'card' => $this->card,
            'meta' => $this->meta,
            'redirect_url' => $this->redirectUrl,
            'redirect_fields' => $this->redirectFields,
            'already_verified' => $this->alreadyVerified,
        ], static fn (mixed $value): bool => ! in_array($value, ['', [], false], true));
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
