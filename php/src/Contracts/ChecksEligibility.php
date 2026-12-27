<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Eligibility;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\PaymentException;

/** A gateway that available() asks about an amount. */
interface ChecksEligibility
{
    /** @throws PaymentException */
    public function eligible(Money $amount): Eligibility;
}
