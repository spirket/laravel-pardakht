<?php

namespace Negahi\Pardakht;

/**
 * The JSON and the cast of a Contracts\Data.
 *
 * @internal
 */
trait Kept
{
    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }

    /** @param  array<array-key, mixed>  $arguments */
    public static function castUsing(array $arguments): DataCast
    {
        return new DataCast(self::class);
    }
}
