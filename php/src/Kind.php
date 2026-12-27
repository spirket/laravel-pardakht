<?php

namespace Negahi\Pardakht;

/** What sort of service a gateway is. */
enum Kind: string
{
    case Bank = 'bank';
    case Facilitator = 'facilitator';
    case PayLater = 'pay_later';
}
