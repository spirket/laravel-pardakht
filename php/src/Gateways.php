<?php

namespace Negahi\Pardakht;

use InvalidArgumentException;
use Negahi\Pardakht\Contracts\Gateway;
use Negahi\Pardakht\Gateways\Driver;

/**
 * The gateways that the config has settings for, by their names.
 *
 * @internal
 */
final class Gateways
{
    /** @var array<string, Gateway>|null */
    private ?array $all = null;

    /** @param  array<string, array<string, mixed>>  $config */
    public function __construct(private readonly array $config, private readonly Client $client, private readonly bool $production) {}

    public function find(string $name): ?Gateway
    {
        return $this->all()[$name] ?? null;
    }

    /** @return array<string, Gateway> in the order of the config */
    public function all(): array
    {
        if ($this->all !== null) {
            return $this->all;
        }
        $all = [];
        foreach ($this->config as $name => $settings) {
            $driver = $settings['driver'] ?? null;
            if (! is_string($driver) || ! is_a($driver, Driver::class, true)) {
                throw new InvalidArgumentException("pardakht: the driver of the gateway [$name] is not a ".Driver::class.'.');
            }
            $missing = array_filter($driver::REQUIRED, static fn (string $key): bool => in_array($settings[$key] ?? null, [null, '', false], true));
            if (count($missing) === count($driver::REQUIRED)) {
                continue; // nobody set it up
            }
            if ($missing !== []) {
                throw new InvalidArgumentException("pardakht: the gateway [$name] has no ".implode(', ', $missing).' in config/pardakht.php.');
            }
            if ($this->production && $driver === Gateways\Fake::class) {
                throw new InvalidArgumentException('pardakht: the fake gateway is not for production.');
            }
            $all[$name] = new $driver($name, $settings, $this->client);
        }

        return $this->all = $all;
    }
}
