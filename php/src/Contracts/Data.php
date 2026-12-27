<?php

namespace Negahi\Pardakht\Contracts;

use Illuminate\Contracts\Database\Eloquent\Castable;
use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * What the package gives you to keep. A model can cast a JSON column to it:
 * 'payment' => Payment::class.
 *
 * @extends Arrayable<string, mixed>
 */
interface Data extends Arrayable, Castable, JsonSerializable
{
    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self;

    /** @return array<string, mixed> */
    public function toArray(): array;
}
