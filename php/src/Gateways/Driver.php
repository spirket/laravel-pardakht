<?php

namespace Negahi\Pardakht\Gateways;

use Illuminate\Support\Carbon;
use InvalidArgumentException;
use Negahi\Pardakht\Client;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Contracts\Gateway;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Status;

/** What the gateways of the package share. Extend it for a gateway of your own. */
abstract class Driver implements Gateway
{
    /** The settings without which the gateway can't take payments. */
    public const REQUIRED = [];

    /**
     * The settings of each other service of the company. The gateway is active
     * when it has all of REQUIRED or of one of these.
     *
     * @var list<list<string>>
     */
    public const SERVICES = [];

    /** @var array<string, string> the settings that have a value of their own */
    public const DEFAULTS = [];

    /**
     * The checks of the payer that the gateway does only after it turned them on
     * for the shop's account. The setting payer_checks names those.
     *
     * @var list<PayerCheck>
     */
    public const PAYER_CHECKS = [];

    /** @param  array<string, mixed>  $settings  its entry in the config */
    final public function __construct(
        protected readonly string $name,
        protected readonly array $settings,
        protected readonly Client $client,
    ) {}

    protected function setting(string $key): string
    {
        return (string) (($this->settings[$key] ?? '') ?: (static::DEFAULTS[$key] ?? ''));
    }

    /** @return list<PayerCheck> what the setting payer_checks says is on */
    protected function payerChecks(): array
    {
        $names = array_filter(array_map('trim', explode(',', $this->setting('payer_checks'))));
        $on = array_values(array_filter(static::PAYER_CHECKS, static fn (PayerCheck $check): bool => in_array($check->value, $names, true)));
        if (count($on) < count($names)) {
            throw new InvalidArgumentException("pardakht: payer_checks of the gateway [$this->name] can only have ".implode(',', array_column(static::PAYER_CHECKS, 'value')).'.');
        }

        return $on;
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

    /**
     * Where money stands that the gateway moved in several parts, because banks
     * have a limit for one transfer. When only some of them arrived, a person must
     * look.
     *
     * @param  list<Status>  $parts
     *
     * @throws PaymentException
     */
    protected static function together(array $parts): Status
    {
        $all = static fn (Status $status): bool => array_filter($parts, static fn (Status $part): bool => $part !== $status) === [];

        return match (true) {
            $parts === [], in_array(Status::Unknown, $parts, true) => throw new PaymentException(Code::UnknownResult, '', "the gateway doesn't tell where the money is", Status::Unknown),
            in_array(Status::Pending, $parts, true) => Status::Pending,
            $all(Status::Paid) => Status::Paid,
            in_array(Status::Paid, $parts, true) => throw new PaymentException(Code::UnknownResult, '', 'only a part of the money arrived', Status::Unknown),
            $all(Status::Canceled) => Status::Canceled,
            default => Status::Failed,
        };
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

    /**
     * Makes sure that the gateway has the payment with its own amount, before the
     * money is taken. An answer without an amount doesn't tell that the payment
     * failed.
     *
     * @param  bool  $taken  whether an earlier verify took the money
     *
     * @throws PaymentException
     */
    protected static function sameAmount(int $rials, Payment $payment, bool $taken = false): void
    {
        if ($rials <= 0) {
            throw new PaymentException(Code::UnknownError, '', 'the answer has no amount');
        }
        if ($taken) {
            $payment->took(Money::rial($rials));
        }
        if ($rials !== $payment->amount->rials) {
            throw new PaymentException(Code::AmountMismatch, '', "the payment is of $rials");
        }
    }
}
