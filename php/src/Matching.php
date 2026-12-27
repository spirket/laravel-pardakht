<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * The answer of match().
 */
final class Matching implements Data
{
    use Kept;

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

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['matched'],
            $data['similarity'],
        );
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'matched' => $this->matched,
            'similarity' => $this->similarity,
        ];
    }
}
