<?php

namespace Negahi\Pardakht;

/** What was asked of a gateway, as logs and events name it. */
enum Operation: string
{
    case Start = 'start';
    case Verify = 'verify';
    case Settle = 'settle';
    case Reverse = 'reverse';
    case Refund = 'refund';
    case Deliver = 'deliver';
    case Update = 'update';
    case Status = 'status';
    case RefundStatus = 'refund_status';
    case Eligible = 'eligible';

    /** Whether the operation changes something at the gateway. */
    public function changes(): bool
    {
        return ! in_array($this, [self::Status, self::RefundStatus, self::Eligible], true);
    }
}
