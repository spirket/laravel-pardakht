<?php

namespace Negahi\Pardakht\Gateways;

use Illuminate\Support\Carbon;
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
     * An order's ID for a bank that takes only numbers: the ID itself when it is
     * a number of up to 15 digits, or 15 digits made from it.
     */
    protected static function number(string $id): int
    {
        if (strlen($id) <= 15 && (string) (int) $id === $id && (int) $id >= 0) {
            return (int) $id;
        }

        return 100_000_000_000_000 + (int) hexdec(substr(hash('sha256', $id), 0, 15)) % 900_000_000_000_000;
    }

    /** The time that the banks write without a zone. Iran has no summer time. */
    protected static function tehran(string $format): string
    {
        return Carbon::now('+03:30')->format($format);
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
