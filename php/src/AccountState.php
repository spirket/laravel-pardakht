<?php

namespace Negahi\Pardakht;

/** Whether an account takes money. */
enum AccountState: string
{
    case Active = 'active';
    case Blocked = 'blocked';
    case Idle = 'idle';
}
