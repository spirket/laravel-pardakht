<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Factory;
use Illuminate\Support\ServiceProvider;

/** Builds the package from its config. Laravel finds it by itself. */
final class PardakhtServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(dirname(__DIR__).'/config/pardakht.php', 'pardakht');

        // Scoped, because the client keeps the context of the running operation.
        $this->app->scoped(Pardakht::class, static function (Application $app): Pardakht {
            $config = $app->make('config')->get('pardakht');
            $cache = $app->make('cache')->store($config['cache'] ?? null);
            $client = new Client($app->make(Factory::class), $cache, $app->make('log')->channel($config['log'] ?? null), (bool) $config['log_bodies'], (int) $config['timeout']);
            $store = $config['store'] ? new Store($app->make('db')->connection()) : null;
            $gateways = new Gateways($config['gateways'], $client, $app->environment() === 'production');

            return new Pardakht($gateways, new Runner($gateways, $client, $cache, $app->make('events'), $store), $client, $cache, $store, $config['default']);
        });
    }

    public function boot(): void
    {
        if ($this->app->runningInConsole()) {
            $this->publishes([dirname(__DIR__).'/config/pardakht.php' => $this->app->configPath('pardakht.php')], 'pardakht-config');
            if ($this->app->make('config')->get('pardakht.store')) {
                $this->loadMigrationsFrom(dirname(__DIR__).'/database/migrations');
            }
        }
    }
}
