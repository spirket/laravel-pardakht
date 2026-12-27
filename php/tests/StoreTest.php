<?php

namespace Negahi\Pardakht\Tests;

use Illuminate\Foundation\Testing\RefreshDatabase;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Status;

final class StoreTest extends TestCase
{
    use RefreshDatabase;

    protected function defineEnvironment($app): void
    {
        $app['config']->set(['pardakht.store' => true, 'pardakht.gateways.fake.enabled' => true]);
        $app['config']->set('database.default', 'test');
        $app['config']->set('database.connections.test', ($url = getenv('PARDAKHT_TEST_DATABASE_URL'))
            ? ['driver' => explode(':', $url)[0], 'url' => $url]
            : ['driver' => 'sqlite', 'database' => ':memory:']);
    }

    /** As the application does after it published them. */
    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(dirname(__DIR__).'/database/migrations');
    }

    public function test_store(): void
    {
        $payment = Pardakht::start(new Order('1', Money::toman(250_000), 'https://shop.test/callback', gateway: 'fake'));
        Pardakht::verify($payment, null);
        Pardakht::refund($payment, new Refund('r1', Money::toman(1)));

        $found = Pardakht::find('1');
        $this->assertSame([2_500_000, 'fake-1', Status::Paid], [$found?->amount->rials, $found?->token, $found?->status]);
        $this->assertNull(Pardakht::find('2'));

        $history = Pardakht::history('1');
        $this->assertSame(['start', 'verify', 'refund'], $history->pluck('operation')->all());
        $this->assertSame(['r1', 10, 'refunded'], [$history[2]->refund_id, (int) $history[2]->amount, $history[2]->status]);
    }
}
