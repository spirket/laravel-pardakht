<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Database\Eloquent\CastsAttributes;
use Illuminate\Database\Eloquent\Model;
use Negahi\Pardakht\Contracts\Data;

/**
 * Keeps a Contracts\Data in a JSON column of a model.
 *
 * @implements CastsAttributes<Data, Data|array<string, mixed>>
 *
 * @internal
 */
final class DataCast implements CastsAttributes
{
    /** @param  class-string<Data>  $class */
    public function __construct(private readonly string $class) {}

    /** @param  array<string, mixed>  $attributes */
    public function get(Model $model, string $key, mixed $value, array $attributes): ?Data
    {
        return $value === null ? null : $this->class::fromArray(json_decode($value, true, flags: JSON_THROW_ON_ERROR));
    }

    /** @param  array<string, mixed>  $attributes */
    public function set(Model $model, string $key, mixed $value, array $attributes): ?string
    {
        return $value === null ? null : json_encode($value, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE);
    }
}
