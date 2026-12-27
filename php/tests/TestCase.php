<?php

namespace Negahi\Pardakht\Tests;

use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use Negahi\Pardakht\PardakhtServiceProvider;
use Orchestra\Testbench\TestCase as Testbench;

abstract class TestCase extends Testbench
{
    /** @return list<class-string> */
    protected function getPackageProviders($app): array
    {
        return [PardakhtServiceProvider::class];
    }

    protected function setUp(): void
    {
        parent::setUp();
        Http::preventStrayRequests();
    }

    /** Sets the settings of a gateway, as if they were in .env. */
    protected function gateway(string $name, string $driver, string ...$settings): void
    {
        config()->set("pardakht.gateways.$name", $settings + config("pardakht.gateways.$driver"));
    }

    /** @return array<string, mixed> */
    protected static function fields(Request $request): array
    {
        $fields = json_decode($request->body(), true);
        if (! is_array($fields)) {
            parse_str($request->body(), $fields);
        }

        return $fields;
    }
}
