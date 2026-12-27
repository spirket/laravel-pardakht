<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;

/** A gateway with cancelPayout(). */
interface CancelsPayouts
{
    /** @throws PaymentException */
    public function cancelPayout(Payout $payout): void;
}
