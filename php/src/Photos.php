<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * The photos of a person as data URLs, such as "data:image/jpeg;base64,...". One
 * that the registry doesn't have is empty.
 */
final class Photos implements Data
{
    use Kept;

    /**
     * @param  string  $card  of the national card
     * @param  string  $certificate  of the birth certificate
     */
    public function __construct(
        public readonly string $card,
        public readonly string $certificate,
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['card'],
            $data['certificate'],
        );
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'card' => $this->card,
            'certificate' => $this->certificate,
        ];
    }
}
