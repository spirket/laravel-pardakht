<?php

namespace Negahi\Pardakht\Contracts;

use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Photos;

/** A gateway with photosOf(). */
interface HasPhotos
{
    /** @throws PaymentException */
    public function photosOf(string $nationalCode, string $birthDate): Photos;
}
