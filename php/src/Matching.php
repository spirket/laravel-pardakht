<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * The answer of match().
 *
 * @implements Arrayable<string, mixed>
 */
final class Matching implements Arrayable, JsonSerializable
{
    /** The least similarity of names that match. */
    public const SIMILAR_ENOUGH = 80;

    /** @param  int  $similarity  how much the names are like the registered ones, from 0 to 100, when a name was compared */
    public function __construct(
        public readonly bool $matched,
        public readonly int $similarity = 0,
    ) {}

    /** The answer for names, which match from 80. */
    public static function names(int $similarity): self
    {
        return new self($similarity >= self::SIMILAR_ENOUGH, $similarity);
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'matched' => $this->matched,
            'similarity' => $this->similarity,
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
