<?php

namespace Negahi\Pardakht;

use Closure;
use InvalidArgumentException;
use Negahi\Pardakht\Contracts\Gateway;
use Negahi\Pardakht\Gateways\Driver;

/**
 * The gateways of one operation: the accounts that the application gives, or
 * those that the config has settings for when it gives none.
 *
 * @internal
 */
final class Gateways
{
    public const DRIVERS = [
        'zarinpal' => Gateways\Zarinpal::class,
        'zibal' => Gateways\Zibal::class,
        'jibit' => Gateways\Jibit::class,
        'vandar' => Gateways\Vandar::class,
        'payping' => Gateways\PayPing::class,
        'nextpay' => Gateways\NextPay::class,
        'aqayepardakht' => Gateways\AqayePardakht::class,
        'novinopay' => Gateways\NovinoPay::class,
        'sepal' => Gateways\Sepal::class,
        'paystar' => Gateways\PayStar::class,
        'bitpay' => Gateways\BitPay::class,
        'shepa' => Gateways\Shepa::class,
        'parspal' => Gateways\ParsPal::class,
        'irandargah' => Gateways\IranDargah::class,
        'payfa' => Gateways\Payfa::class,
        'sepordeh' => Gateways\Sepordeh::class,
        'saman' => Gateways\Saman::class,
        'mellat' => Gateways\Mellat::class,
        'parsian' => Gateways\Parsian::class,
        'sadad' => Gateways\Sadad::class,
        'pasargad' => Gateways\Pasargad::class,
        'irankish' => Gateways\IranKish::class,
        'asanpardakht' => Gateways\AsanPardakht::class,
        'sepehr' => Gateways\Sepehr::class,
        'digipay' => Gateways\Digipay::class,
        'torobpay' => Gateways\TorobPay::class,
        'snapppay' => Gateways\SnappPay::class,
        'azki' => Gateways\Azki::class,
        'tara' => Gateways\Tara::class,
        'bajet' => Gateways\Bajet::class,
        'vibe' => Gateways\Vibe::class,
        'etebarino' => Gateways\Etebarino::class,
        'fake' => Gateways\Fake::class,
    ];

    /** @var array<string, GatewayAccount>|null by name and in their order; null until the first question */
    private ?array $accounts = null;

    /** Whether the application gave them. */
    private bool $given = false;

    /**
     * @param  Closure(): ?Closure  $resolver  what gatewaysUsing() has now
     * @param  array<string, array<string, mixed>>  $config
     */
    public function __construct(
        private readonly Closure $resolver,
        private readonly array $config,
        private readonly ?string $default,
        private readonly Client $client,
        private readonly bool $production,
    ) {}

    /** For one operation, which asks the application at most once. Nothing stays for the next one. */
    public function now(): self
    {
        $now = clone $this;
        $now->accounts = null;

        return $now;
    }

    /**
     * The account for something new: the one with this name, or the first of the
     * driver with this name, or the first of all for an empty one. Of several, it
     * is the first that takes the amount.
     *
     * @return array{Gateway, Info}|null
     */
    public function open(string $name, ?Money $amount = null): ?array
    {
        $active = $this->active();
        if ($name === '' && ! $this->given) {
            $name = (string) $this->default;
        }
        if ($name === '') {
            $found = array_filter($active, static fn (array $opened): bool => $opened[1]->kind !== Kind::Services) ?: $active;
        } elseif (isset($active[$name])) {
            return $active[$name];
        } else {
            $found = array_filter($active, fn (string $key): bool => $this->driver($key) === $name, ARRAY_FILTER_USE_KEY);
        }
        foreach ($found as $opened) {
            if ($amount === null || $opened[1]->takes($amount)) {
                return $opened;
            }
        }

        return array_values($found)[0] ?? null;
    }

    /**
     * The account of a payment that started. It can be turned off since then, or be
     * one of the config from before the application gave its own.
     *
     * @return array{Gateway, Info}|null
     */
    public function of(string $name): ?array
    {
        $account = $this->accounts()[$name] ?? $this->fromConfig()[$name] ?? null;

        return $account === null ? null : $this->build($account);
    }

    /**
     * What takes new payments. An account of the application with a wrong setting
     * is left out, so that it can't stop the others.
     *
     * @return array<string, array{Gateway, Info}>
     */
    public function active(): array
    {
        $active = [];
        foreach ($this->accounts() as $name => $account) {
            if (! $account->active) {
                continue;
            }
            try {
                $active[$name] = $this->build($account);
            } catch (InvalidArgumentException $e) {
                if (! $this->given) {
                    throw $e;
                }
                $this->client->log('error', 'an account is left out', ['gateway' => $name, 'error' => $e->getMessage()]);
            }
        }

        return $active;
    }

    /** The driver of an account of the application, or nothing for one of the config. */
    public function driver(string $name): string
    {
        return $this->given ? $this->accounts()[$name]->driver : '';
    }

    /** @return array<string, GatewayAccount> */
    private function accounts(): array
    {
        if ($this->accounts !== null) {
            return $this->accounts;
        }
        $resolver = ($this->resolver)();
        $accounts = [];
        foreach ($resolver === null ? [] : $resolver() ?? [] as $account) {
            if (! $account instanceof GatewayAccount) {
                throw new InvalidArgumentException('pardakht: gatewaysUsing() must return a list of '.GatewayAccount::class.'.');
            }
            if ($account->name === '' || isset($accounts[$account->name])) {
                throw new InvalidArgumentException("pardakht: two accounts have the name [$account->name], or it is empty.");
            }
            $accounts[$account->name] = $account;
        }
        $this->given = $accounts !== [];
        uasort($accounts, static fn (GatewayAccount $a, GatewayAccount $b): int => $a->priority <=> $b->priority);

        return $this->accounts = $this->given ? $accounts : $this->fromConfig();
    }

    /** @return array<string, GatewayAccount> those that somebody set up, in the order of the config */
    private function fromConfig(): array
    {
        $accounts = [];
        foreach ($this->config as $name => $settings) {
            $account = new GatewayAccount($name, is_string($settings['driver'] ?? null) ? $settings['driver'] : '', $settings);
            $driver = self::driverOf($account);
            foreach ([$driver::REQUIRED, ...$driver::SERVICES] as $group) {
                if (count(self::missing($group, $settings)) < count($group)) {
                    $accounts[$name] = $account;
                }
            }
        }

        return $accounts;
    }

    /** @return array{Gateway, Info} */
    private function build(GatewayAccount $account): array
    {
        $driver = self::driverOf($account);
        $missing = [];
        foreach ([$driver::REQUIRED, ...$driver::SERVICES] as $group) {
            $empty = self::missing($group, $account->settings);
            if (count($empty) < count($group)) { // else the application doesn't use it
                $missing = [...$missing, ...$empty];
                $used = true;
            }
        }
        $missing = isset($used) ? $missing : $driver::REQUIRED;
        if ($missing !== []) {
            throw new InvalidArgumentException("pardakht: the gateway [$account->name] has no ".implode(', ', $missing).'.');
        }
        if ($this->production && $driver === Gateways\Fake::class) {
            throw new InvalidArgumentException('pardakht: the fake gateway is not for production.');
        }
        $gateway = new $driver($account->name, $account->settings, $this->client);

        return [$gateway, $gateway->info()->limited($account->limit)];
    }

    /** @return class-string<Driver> */
    private static function driverOf(GatewayAccount $account): string
    {
        $driver = self::DRIVERS[$account->driver] ?? $account->driver;
        if (! is_a($driver, Driver::class, true)) {
            throw new InvalidArgumentException("pardakht: the driver of the gateway [$account->name] is not a ".Driver::class.'.');
        }

        return $driver;
    }

    /**
     * @param  list<string>  $group
     * @param  array<string, mixed>  $settings
     * @return list<string>
     */
    private static function missing(array $group, array $settings): array
    {
        return array_values(array_filter($group, static fn (string $key): bool => in_array($settings[$key] ?? null, [null, '', false], true)));
    }
}
