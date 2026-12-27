<?php

namespace Negahi\Pardakht;

use Closure;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Factory;
use Illuminate\Support\ServiceProvider;

/**
 * Builds the package from its config. Laravel finds it by itself. It loads no
 * migration, route, or view: the application publishes what it wants.
 */
final class PardakhtServiceProvider extends ServiceProvider
{
    /** Where the container has what Pardakht::gatewaysUsing() got. */
    public const RESOLVER = 'pardakht.gateways_using';

    public function register(): void
    {
        $this->mergeConfigFrom(dirname(__DIR__).'/config/pardakht.php', 'pardakht');

        // Scoped, because the client keeps the context of the running operation.
        $this->app->scoped(Pardakht::class, static function (Application $app): Pardakht {
            $config = $app->make('config')->get('pardakht');
            $cache = $app->make('cache')->store($config['cache'] ?? null);
            $client = new Client($app->make(Factory::class), $cache, $app->make('log')->channel($config['log'] ?? null), (bool) $config['log_bodies'], (int) $config['timeout']);
            $store = $config['store'] ? new Store($app->make('db')->connection()) : null;
            $resolver = static fn (): ?Closure => $app->bound(self::RESOLVER) ? $app->make(self::RESOLVER) : null;
            $gateways = new Gateways($resolver, $config['gateways'], $config['default'], $client, $app->environment() === 'production');

            return new Pardakht($gateways, new Runner($gateways, $client, $cache, $app->make('events'), $store), $client, $cache, $store);
        });
    }

    public function boot(): void
    {
        if ($this->app->runningInConsole()) {
            $this->publishes([dirname(__DIR__).'/config/pardakht.php' => $this->app->configPath('pardakht.php')], 'pardakht-config');
            $this->publishes([dirname(__DIR__).'/database/migrations' => $this->app->databasePath('migrations')], 'pardakht-migrations');
        }
    }
}
