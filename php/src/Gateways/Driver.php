<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Client;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Gateway;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;

/** What the gateways of the package share. Extend it for a gateway of your own. */
abstract class Driver implements Gateway
{
    /** The settings without which the gateway can't work. */
    public const REQUIRED = [];

    /** @param  array<string, mixed>  $settings  its entry in the config */
    final public function __construct(
        protected readonly string $name,
        protected readonly array $settings,
        protected readonly Client $client,
    ) {}

    protected function setting(string $key): string
    {
        return (string) ($this->settings[$key] ?? '');
    }

    /**
     * The fields that are not empty.
     *
     * @param  array<string, string>  $fields
     * @return array<string, string>
     */
    protected static function filled(array $fields): array
    {
        return array_filter($fields, static fn (string $value): bool => $value !== '');
    }

    /**
     * Makes sure that the callback is of this payment, and not of another one
     * that the customer paid before.
     *
     * @throws PaymentException
     */
    protected static function same(string $got, string $expected, string $field): void
    {
        if ($got !== $expected) {
            throw new PaymentException(Code::CallbackMismatch, '', "the callback has another $field");
        }
    }

    /** @throws PaymentException */
    protected static function sameAmount(int $rials, Payment $payment): void
    {
        if ($rials !== $payment->amount->rials) {
            throw new PaymentException(Code::AmountMismatch, '', "the payment is of $rials");
        }
    }
}
