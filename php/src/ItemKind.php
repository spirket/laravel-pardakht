<?php

namespace Negahi\Pardakht;

/** What sort of thing an item is, which decides if it can be bought on credit. */
enum ItemKind: int
{
    case Durable = 0;
    case Consumable = 1;
    case Service = 2;
    case SemiDurable = 3;
}
