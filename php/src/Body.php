<?php

namespace Negahi\Pardakht;

/**
 * JSON whose types can't be trusted: gateways write the same number with and
 * without quotes, and an empty object as a list. What is missing reads as empty.
 */
class Body
{
    public function __construct(protected readonly mixed $value) {}

    /** A tracking code can be too long for a number, so big ones stay text. */
    public static function parse(string $json): self
    {
        return new self(json_decode($json, true, 512, JSON_BIGINT_AS_STRING));
    }

    /** The value under these keys. */
    public function at(string ...$keys): self
    {
        $value = $this->value;
        foreach ($keys as $key) {
            $value = is_array($value) ? $value[$key] ?? null : null;
        }

        return new self($value);
    }

    /** The text or number under these keys. */
    public function text(string ...$keys): string
    {
        $value = $this->at(...$keys)->value;

        return is_string($value) || is_int($value) || is_float($value) ? (string) $value : '';
    }

    /** The number under these keys, without its decimals. */
    public function int(string ...$keys): int
    {
        return (int) $this->text(...$keys);
    }

    /** Whether the value under these keys is true. */
    public function true(string ...$keys): bool
    {
        return $this->at(...$keys)->value === true;
    }

    /** Whether there is a value under these keys, also an empty list. */
    public function has(string ...$keys): bool
    {
        return $this->at(...$keys)->value !== null;
    }

    /** Whether the value under these keys is a list, also an empty one. */
    public function isList(string ...$keys): bool
    {
        $value = $this->at(...$keys)->value;

        return is_array($value) && array_is_list($value);
    }

    /** @return list<self> the values of the list under these keys */
    public function list(string ...$keys): array
    {
        $value = $this->at(...$keys)->value;

        return is_array($value) && array_is_list($value) ? array_map(static fn (mixed $item): self => new self($item), $value) : [];
    }
}
