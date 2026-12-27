<?php

namespace Negahi\Pardakht\Tests;

use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Schema;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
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

    public function test_the_events_remember_a_refund(): void
    {
        $this->gateway('jibit', 'jibit', api_key: 'k', secret_key: 's');
        $sent = 0;
        Http::fake([
            '*/tokens' => Http::response(['accessToken' => 'T']),
            '*/refunds/*' => Http::response(['transfers' => []]),
            '*/purchases/refund' => static function () use (&$sent) {
                return ++$sent === 1 ? throw new ConnectionException : Http::response(['transferId' => str_repeat('1', 400)]);
            },
        ]);
        $payment = new Payment('1', 'jibit', Money::rial(1_000_000), Status::Paid, token: '3301');
        $send = static function (callable $ask) use ($payment): ?Code {
            Cache::flush();
            try {
                $ask($payment, new Refund('r1', Money::rial(500_000)));
            } catch (PaymentException $e) {
                return $e->reason;
            }

            return null;
        };
        $this->assertSame([Code::UnknownResult, Code::UnknownResult, 1], [$send(Pardakht::refund(...)), $send(Pardakht::refund(...)), $sent]);
        $this->assertSame(Code::RefundNotFound, $send(Pardakht::refundStatus(...)));
        $this->assertSame([null, null, 2], [$send(Pardakht::refund(...)), $send(Pardakht::refund(...)), $sent]);
        $this->assertSame(255, mb_strlen(Pardakht::history('1')->last()->tracking_code));
    }

    public function test_the_stored_payment_never_goes_back(): void
    {
        $this->gateway('jibit', 'jibit', api_key: 'k', secret_key: 's');
        $state = 'IN_PROGRESS';
        Http::fake([
            '*/tokens' => Http::response(['accessToken' => 'T']),
            '*/purchases?*' => static function () use (&$state) {
                return Http::response(['elements' => [['amount' => 2_500_000, 'state' => $state]]]);
            },
            '*/purchases' => Http::sequence()
                ->push(['purchaseId' => 3301, 'pspSwitchingUrl' => 'https://bank.test'])
                ->push(['errors' => [['code' => 'clientReferenceNumber.duplicated']]], 400),
        ]);
        $order = new Order('1', Money::toman(250_000), 'https://shop.test/callback', gateway: 'jibit');
        $is = fn (Status $status) => $this->assertSame([$status, '3301'], [Pardakht::find('1')?->status, Pardakht::find('1')?->token]);

        $payment = Pardakht::start($order);
        $is(Status::Pending);
        $state = 'SUCCESS';
        Pardakht::verify($payment, null);
        $is(Status::Paid);
        $state = 'IN_PROGRESS'; // a slow answer from before the verify
        Pardakht::status($payment);
        $is(Status::Paid);
        try {
            Pardakht::start($order);
            $this->fail();
        } catch (PaymentException $e) {
            $this->assertSame(Code::DuplicateOrder, $e->reason);
        }
        $is(Status::Paid);
        $state = 'REVERSED';
        Pardakht::status($payment);
        $is(Status::Reversed);
        $this->assertCount(5, Pardakht::history('1'));
    }

    public function test_the_store_never_ends_a_transaction(): void
    {
        if (DB::getDriverName() === 'mysql' || DB::getDriverName() === 'mariadb') {
            $this->markTestSkipped("A change of a table ends the test's own transaction there, and a failed query ends none.");
        }
        $payment = Pardakht::start(new Order('1', Money::toman(250_000), 'https://shop.test/callback', gateway: 'fake'));
        Schema::rename('pardakht_payments', 'away');
        DB::transaction(static function () use ($payment): void {
            Pardakht::verify($payment, null);
            DB::table('pardakht_events')->where('operation', 'start')->update(['bank_code' => 'kept']);
        });
        Schema::rename('away', 'pardakht_payments');
        $this->assertSame(['kept', ''], Pardakht::history('1')->pluck('bank_code')->all());
    }
}
