<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * What a checkout page shows of a gateway.
 *
 * @implements Arrayable<string, mixed>
 */
final class Info implements Arrayable, JsonSerializable
{
    /**
     * @param  string  $title  in Persian
     * @param  Money|null  $min  the least amount that the gateway takes; null when its documentation tells none
     * @param  bool  $toman  the gateway counts in tomans, so it can't take an amount whose rials don't end in a zero
     * @param  Eligibility|null  $note  the service's words for the customer, such as the installments; only available() has it
     * @param  list<PayerCheck>  $payerChecks  what the gateway really enforces of an order's payer
     * @param  bool  $hashesCards  verify() brings the SHA-256 of the card's number, so allowed cards are always compared
     */
    public function __construct(
        public readonly string $name,
        public readonly string $title,
        public readonly Kind $kind,
        public readonly ?Money $min = null,
        public readonly ?Money $max = null,
        public readonly bool $toman = false,
        public readonly ?Eligibility $note = null,
        public readonly array $payerChecks = [],
        public readonly bool $hashesCards = false,
    ) {}

    /**
     * What the gateway enforces for this payer. A part that is not in the list
     * goes to the gateway at most as a hint.
     *
     * @return list<PayerCheck>
     */
    public function enforces(Payer $payer): array
    {
        return array_values(array_filter($this->payerChecks, static fn (PayerCheck $check): bool => match ($check) {
            PayerCheck::NationalCode => $payer->nationalCode !== '',
            PayerCheck::Mobile => $payer->mobile !== '',
            PayerCheck::Card => $payer->card() !== '',
            PayerCheck::Cards => $payer->cards !== [],
        }));
    }

    public function takes(Money $amount): bool
    {
        return $this->kind !== Kind::Services
            && ! ($this->toman && $amount->rials % 10 !== 0)
            && ($this->min === null || $amount->rials >= $this->min->rials)
            && ($this->max === null || $amount->rials <= $this->max->rials);
    }

    public function with(Eligibility $note): self
    {
        return new self($this->name, $this->title, $this->kind, $this->min, $this->max, $this->toman, $note, $this->payerChecks, $this->hashesCards);
    }

    /** With an account's own limit, when it is lower than the gateway's. */
    public function limited(?Money $limit): self
    {
        if ($limit === null || ($this->max !== null && $this->max->rials <= $limit->rials)) {
            return $this;
        }

        return new self($this->name, $this->title, $this->kind, $this->min, $limit, $this->toman, $this->note, $this->payerChecks, $this->hashesCards);
    }

    /** @return array<string, mixed> with the amounts in rials */
    public function toArray(): array
    {
        return [
            'name' => $this->name,
            'title' => $this->title,
            'kind' => $this->kind->value,
            'min' => $this->min?->rials,
            'max' => $this->max?->rials,
            'toman' => $this->toman,
            'note' => $this->note === null ? null : get_object_vars($this->note),
            'payer_checks' => array_column($this->payerChecks, 'value'),
            'hashes_cards' => $this->hashesCards,
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
