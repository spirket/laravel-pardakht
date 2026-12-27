<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * The photos of a person as data URLs, such as "data:image/jpeg;base64,...". One
 * that the registry doesn't have is empty.
 *
 * @implements Arrayable<string, mixed>
 */
final class Photos implements Arrayable, JsonSerializable
{
    /**
     * @param  string  $card  of the national card
     * @param  string  $certificate  of the birth certificate
     */
    public function __construct(
        public readonly string $card,
        public readonly string $certificate,
    ) {}

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'card' => $this->card,
            'certificate' => $this->certificate,
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
