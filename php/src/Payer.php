<?php

namespace Negahi\Pardakht;

use SensitiveParameter;

/**
 * Who must pay, when that matters: the owner of a national code or of a mobile
 * number, or anyone with one of the allowed cards. Each gateway gets what it has a
 * field for, and Info tells what it really enforces.
 */
final class Payer
{
    /** @var list<string> */
    public readonly array $cards;

    /** @param  list<string>  $cards  the whole numbers of the cards that may pay */
    public function __construct(
        #[SensitiveParameter] public readonly string $nationalCode = '',
        #[SensitiveParameter] public readonly string $mobile = '',
        #[SensitiveParameter] array $cards = [],
    ) {
        $this->cards = array_values(array_unique(str_replace([' ', '-'], '', $cards)));
    }

    /** The only card that may pay, or nothing when there are none or more. */
    public function card(): string
    {
        return count($this->cards) === 1 ? $this->cards[0] : '';
    }

    /** @internal */
    public function valid(): bool
    {
        return preg_match('/^(\d{10})?$/D', $this->nationalCode) === 1
            && preg_match('/^(09\d{9})?$/D', $this->mobile) === 1
            && preg_grep('/^\d{16}$/D', $this->cards, PREG_GREP_INVERT) === [];
    }

    /**
     * What a payment keeps, so that verify can compare: what the gateway enforces,
     * and the hashes of the allowed cards.
     *
     * @internal
     *
     * @return array{enforced?: list<string>, cards?: array<string, string>}
     */
    public function kept(Info $info): array
    {
        if ($this->nationalCode === '' && $this->mobile === '' && $this->cards === []) {
            return [];
        }
        $cards = [];
        foreach ($this->cards as $card) {
            $cards[strtoupper(hash('sha256', $card))] = substr($card, 0, 6).'******'.substr($card, -4);
        }

        return ['enforced' => array_column($info->enforces($this), 'value')] + ($cards === [] ? [] : ['cards' => $cards]);
    }

    /**
     * Compares who paid with the order's payer. It is null for an order without one.
     *
     * @internal
     */
    public static function matched(Payment $payment, Info $info): ?PayerMatch
    {
        if ($payment->payer === []) {
            return null;
        }
        $cards = $payment->payer['cards'] ?? [];
        if (isset($cards[$payment->cardHash])) {
            return PayerMatch::Yes;
        }
        if ($cards !== []) {
            // The start and the end of the card are enough for a no, but not for a yes.
            $seen = preg_match('/^(\d{6})\d*\D+\d*(\d{4})$/D', str_replace([' ', '-'], '', $payment->card), $ends) === 1;
            if (($seen && ! in_array("$ends[1]******$ends[2]", $cards, true)) || ($payment->cardHash !== '' && $info->hashesCards)) {
                return PayerMatch::No;
            }
        }

        return ($payment->payer['enforced'] ?? []) === [] ? PayerMatch::Unknown : PayerMatch::Yes;
    }
}
