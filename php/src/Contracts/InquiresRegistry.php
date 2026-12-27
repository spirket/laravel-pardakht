<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Company;
use Negahi\Pardakht\Foreigner;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Signers;

/** A gateway with foreignerOf(), companyOf(), and signersOf(). */
interface InquiresRegistry
{
    /** @throws PaymentException */
    public function foreignerOf(string $fida): Foreigner;

    /** @throws PaymentException */
    public function companyOf(string $nationalId): Company;

    /** @throws PaymentException */
    public function signersOf(string $nationalId): Signers;
}
