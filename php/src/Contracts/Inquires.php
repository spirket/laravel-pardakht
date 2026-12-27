<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\Account;
use Negahi\Pardakht\Address;
use Negahi\Pardakht\Identity;
use Negahi\Pardakht\Matching;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Person;

/** A gateway with accountOf(), match(), identityOf(), and addressOf(). */
interface Inquires
{
    /** @throws PaymentException */
    public function accountOf(string $cardOrIban): Account;

    /** @throws PaymentException */
    public function match(Person $person): Matching;

    /** @throws PaymentException */
    public function identityOf(string $nationalCode, string $birthDate): Identity;

    /** @throws PaymentException */
    public function addressOf(string $postalCode): Address;
}
