<?php

namespace Negahi\Pardakht;

use Negahi\Pardakht\Contracts\Data;

/**
 * Whose signatures bind a company.
 */
final class Signers implements Data
{
    use Kept;

    /**
     * @param  string  $rule  the text of the registry, such as "two of the board's members"
     * @param  list<Member>  $members  the board
     */
    public function __construct(
        public readonly string $rule,
        public readonly array $members,
    ) {}

    /** @param  array<string, mixed>  $data  what toArray() returned */
    public static function fromArray(array $data): self
    {
        return new self(
            $data['rule'],
            array_map(Member::fromArray(...), array_values($data['members'])),
        );
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return [
            'rule' => $this->rule,
            'members' => array_map(static fn (Member $member): array => $member->toArray(), $this->members),
        ];
    }
}
