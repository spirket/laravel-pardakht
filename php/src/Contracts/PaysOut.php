<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Money;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;

/** A gateway with sendPayout(), payoutStatus(), and balanceOf(). */
interface PaysOut
{
    /** @throws PaymentException */
    public function sendPayout(Payout $payout): void;

    /** @throws PaymentException */
    public function payoutStatus(Payout $payout): void;

    /** @throws PaymentException */
    public function balance(): Money;
}
