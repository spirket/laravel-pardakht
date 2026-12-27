<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Support\Arrayable;
use JsonSerializable;

/**
 * Whose signatures bind a company.
 *
 * @implements Arrayable<string, mixed>
 */
final class Signers implements Arrayable, JsonSerializable
{
    /**
     * @param  string  $rule  the text of the registry, such as "two of the board's members"
     * @param  list<Member>  $members  the board
     */
    public function __construct(
        public readonly string $rule,
        public readonly array $members,
    ) {}

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'rule' => $this->rule,
            'members' => array_map(static fn (Member $member): array => $member->toArray(), $this->members),
        ];
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return $this->toArray();
    }
}
