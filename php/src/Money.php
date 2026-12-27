<?php

namespace Negahi\Pardakht;

use JsonSerializable;
use Stringable;

/**
 * An amount in rials. rial() and toman() make one, so that no amount is ever
 * without its unit. JSON has it as a number of rials.
 */
final class Money implements JsonSerializable, Stringable
{
    private function __construct(public readonly int $rials) {}

    public static function rial(int $amount): self
    {
        return new self($amount);
    }

    public static function toman(int $amount): self
    {
        return new self($amount * 10);
    }

    /** The amount in whole tomans, without the rials that are left. */
    public function tomans(): int
    {
        return intdiv($this->rials, 10);
    }

    public function equals(self $other): bool
    {
        return $this->rials === $other->rials;
    }

    public function jsonSerialize(): int
    {
        return $this->rials;
    }

    public function __toString(): string
    {
        return $this->rials.' IRR';
    }
}
