<?php

namespace Negahi\Pardakht\Tests;

use Illuminate\Cache\ArrayStore;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Request;
use Illuminate\Http\Request as Incoming;
use Illuminate\Log\Events\MessageLogged;
use Illuminate\Support\Env;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\ServiceProvider;
use Negahi\Pardakht\Account;
use Negahi\Pardakht\AccountState;
use Negahi\Pardakht\Client;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Customer;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\GatewayAccount;
use Negahi\Pardakht\Gateways;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Mask;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Operation;
use Negahi\Pardakht\OperationFinished;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PardakhtServiceProvider;
use Negahi\Pardakht\Payer;
use Negahi\Pardakht\PayerCheck;
use Negahi\Pardakht\PayerMatch;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Status;
use RuntimeException;

final class PardakhtTest extends TestCase
{
    private const PAID = ['Authority' => 'A1', 'Status' => 'OK'];

    protected function setUp(): void
    {
        parent::setUp();
        $this->gateway('zarinpal', 'zarinpal', merchant_id: 'first');
    }

    /** @param  list<string>  $fallback */
    private static function order(?string $gateway = null, array $fallback = []): Order
    {
        return new Order('1', Money::toman(250_000), 'https://shop.test/callback', gateway: $gateway, fallback: $fallback);
    }

    private static function started(string $gateway = 'zarinpal'): Payment
    {
        return new Payment('1', $gateway, Money::rial(1000), token: 'A1');
    }

    private static function fails(callable $work): PaymentException
    {
        try {
            $work();
        } catch (PaymentException $e) {
            return $e;
        }
        self::fail('nothing was thrown');
    }

    public function test_every_variable_of_the_config_has_the_name_that_go_and_rust_use(): void
    {
        $variables = [];
        foreach (glob(dirname(__DIR__, 2).'/testdata/*.json') ?: [] as $file) {
            $variables += json_decode((string) file_get_contents($file), true)['env'];
        }
        $env = Env::getRepository();
        foreach ($variables as $name => $value) {
            $env->set($name, $value);
        }
        $gateways = (require dirname(__DIR__).'/config/pardakht.php')['gateways'];
        foreach ($variables as $name => $value) {
            $env->clear($name);
            [$gateway, $setting] = explode('_', strtolower($name), 2);
            $this->assertSame($value, $gateways[$gateway][$setting], $name);
        }
    }

    public function test_several_gateways_and_accounts_are_active_at_once(): void
    {
        $this->gateway('shop2', 'zarinpal', merchant_id: 'second');
        $this->gateway('zibal', 'zibal', merchant: 'zibal');
        $this->assertSame(['zarinpal', 'zibal', 'shop2'], array_column(Pardakht::gateways(), 'name'));

        Http::fake(['*' => Http::response(['data' => ['code' => 100, 'authority' => 'A1']])]);
        $payment = Pardakht::start(self::order('shop2'));
        Pardakht::verify($payment, self::PAID);
        foreach (Http::recorded() as [$request]) {
            $this->assertSame('second', self::fields($request)['merchant_id']);
        }
    }

    public function test_fallback_only_when_the_payment_cannot_start(): void
    {
        $this->gateway('fake', 'fake', enabled: '1');
        Http::fake(fn () => throw new ConnectionException('lost'));

        $payment = Pardakht::start(self::order(fallback: ['fake']));
        $this->assertSame(['fake', Status::Pending], [$payment->gateway, $payment->status]);
        $this->assertSame(Code::UnknownResult, self::fails(fn () => Pardakht::verify(self::started(), self::PAID))->reason);
    }

    public function test_a_gateway_without_an_address(): void
    {
        config()->set('pardakht.gateways.in_place', ['driver' => InPlace::class, 'enabled' => '1']);

        $payment = Pardakht::start(self::order('in_place'));
        $this->assertSame(['t-1', ''], [$payment->token, $payment->redirectUrl]);
    }

    public function test_a_model_casts_a_column_to_a_payment(): void
    {
        $order = new class extends Model
        {
            protected $guarded = [];

            protected $casts = ['payment' => Payment::class, 'account' => Account::class];
        };
        $this->assertNull($order->payment);

        $payment = self::started();
        $order->payment = $payment;
        $order->account = $account = new Account('IR040620000000203505282003', 'آینده', '0203505282003', ['الناز نوروزی'], AccountState::Active);
        $read = $order->newInstance()->setRawAttributes($order->getAttributes());
        $this->assertEquals($payment, $read->payment);
        $this->assertEquals($account, $read->account);

        $read->syncOriginal();
        $read->payment->trackingCode = '7';
        $this->assertTrue($read->isDirty('payment'));
        $this->assertSame('7', $read->toArray()['payment']['tracking_code']);

        $order->payment = $payment->toArray(); // as an application that cast it to an array did
        $this->assertEquals($payment, $order->payment);
        $order->payment = null;
        $this->assertNull($order->getAttributes()['payment']);
    }

    public function test_available(): void
    {
        $this->gateway('torobpay', 'torobpay', client_id: 'c', client_secret: 's', username: 'u', password: 'p');
        Http::fake([
            '*/oauth/token' => Http::response(['access_token' => 'T']),
            '*/eligible*' => Http::response(['successful' => true, 'response' => ['eligible' => true, 'title_message' => '۴ قسط']]),
        ]);
        $both = Pardakht::available(Money::toman(250_000));
        $this->assertSame(['name', 'title', 'kind', 'min', 'max', 'toman', 'note', 'payer_checks', 'hashes_cards'], array_keys($both[0]->toArray()));
        $this->assertSame(['zarinpal', 'torobpay'], array_column($both, 'name'));
        $this->assertSame([Kind::PayLater, '۴ قسط'], [$both[1]->kind, $both[1]->note?->title]);
        $this->assertSame(['zarinpal'], array_column(Pardakht::available(Money::toman(5_000)), 'name'));
    }

    public function test_a_second_callback_does_not_ask_again(): void
    {
        Http::fake(['*' => Http::response(['data' => ['code' => 100, 'ref_id' => 7]])]);
        $payment = self::started();
        $first = Pardakht::verify($payment, Incoming::create('/callback', 'GET', self::PAID));
        $second = Pardakht::verify($payment, self::PAID);

        $this->assertSame([false, true], [$first->alreadyVerified, $second->alreadyVerified]);
        $this->assertSame(['7', '7'], [$first->trackingCode, $second->trackingCode]);
        $this->assertSame(Status::Pending, $payment->status, 'the given payment changed');
        Http::assertSentCount(1);
    }

    public function test_a_receipt_pays_for_one_payment(): void
    {
        $this->gateway('saman', 'saman', terminal_id: '2015');
        $lost = true;
        Http::fake(static function () use (&$lost) {
            return $lost ? throw new ConnectionException('lost') : Http::response(['ResultCode' => 0, 'TransactionDetail' => ['OrginalAmount' => 1000]]);
        });
        $verify = static fn (string $id): Payment => Pardakht::verify(
            new Payment($id, 'saman', Money::rial(1000), token: "T$id"),
            ['State' => 'OK', 'Status' => '2', 'ResNum' => $id, 'RefNum' => 'receipt'],
        );

        $this->assertSame(Code::UnknownResult, self::fails(static fn () => $verify('1'))->reason);
        $lost = false;
        $this->assertTrue($verify('1')->paid());
        $this->assertSame(Code::CallbackMismatch, self::fails(static fn () => $verify('2'))->reason);
    }

    public function test_two_callbacks_at_once_wait_for_each_other(): void
    {
        config()->set('pardakht.timeout', 1);
        Http::fake();
        $lock = Cache::lock(Client::key('lock', 'zarinpal', 'A1'), 10);
        $lock->get();

        $error = self::fails(fn () => Pardakht::verify(self::started(), self::PAID));
        $this->assertSame([Code::InProgress, Status::Pending], [$error->reason, $error->status]);
        Http::assertNothingSent();
        $lock->release();
    }

    public function test_a_cache_that_is_down_does_not_keep_an_order_from_its_money(): void
    {
        Cache::extend('broken', fn () => Cache::repository(new class extends ArrayStore
        {
            public function get($key): mixed
            {
                throw new RuntimeException('down');
            }

            public function put($key, $value, $seconds): bool
            {
                throw new RuntimeException('down');
            }

            public function lock($name, $seconds = 0, $owner = null): never
            {
                throw new RuntimeException('down');
            }
        }));
        config()->set(['cache.stores.broken' => ['driver' => 'broken'], 'pardakht.cache' => 'broken']);
        Http::fake(['*' => Http::response(['data' => ['code' => 100, 'ref_id' => 7]])]);

        $this->assertTrue(Pardakht::verify(self::started(), self::PAID)->paid());
    }

    public function test_events(): void
    {
        $this->gateway('fake', 'fake', enabled: '1');
        Event::fake([OperationFinished::class]);
        $payment = Pardakht::start(self::order('fake'));
        Pardakht::verify($payment, null);
        $error = self::fails(fn () => Pardakht::reverse($payment));

        Event::assertDispatched(fn (OperationFinished $e): bool => $e->operation === Operation::Verify && $e->error === null && $e->payment->status === Status::Paid);
        Event::assertDispatched(fn (OperationFinished $e): bool => $e->operation === Operation::Reverse && $e->error === $error && $error->reason === Code::Unsupported);
    }

    public function test_a_listener_that_fails_does_not_fail_the_payment(): void
    {
        $this->gateway('fake', 'fake', enabled: '1');
        Event::listen(OperationFinished::class, fn () => throw new RuntimeException('listener'));

        $this->assertTrue(Pardakht::verify(self::started('fake'), null)->paid());
    }

    public function test_logs_have_no_secrets(): void
    {
        config()->set('pardakht.log_bodies', true);
        $this->gateway('digipay', 'digipay', client_id: 'c', client_secret: 's3cret', username: 'u', password: 'pa55word');
        $logs = '';
        Event::listen(function (MessageLogged $e) use (&$logs): void {
            $logs .= "$e->level $e->message ".json_encode($e->context, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES)."\n";
        });
        Http::fake([
            '*/oauth/token' => Http::response(['access_token' => 'T0KEN-VALUE', 'expires_in' => 100]),
            '*' => Http::response(['result' => ['status' => 9011, 'message' => 'کارت 6037991234561234 موبایل 09121234567']]),
        ]);

        $order = new Order('1', Money::toman(250_000), 'https://shop.test/callback', gateway: 'digipay', customer: new Customer(mobile: '09121234567'));
        self::fails(fn () => Pardakht::start($order));
        $payment = new Payment('1', 'digipay', $order->amount, token: 't1cket');
        self::fails(fn () => Pardakht::verify($payment, ['providerId' => '1', 'amount' => '2500000', 'trackingCode' => '77']));

        foreach (['s3cret', 'pa55word', 'T0KEN-VALUE', '6037991234561234', '09121234567', 't1cket'] as $secret) {
            $this->assertStringNotContainsString($secret, $logs);
        }
        foreach (['603799******1234', '"bank_code":"9011"', '"error":"unknown_result"', 'error pardakht: verify failed', '"http_status":200', '"duration_ms":', '"payment_id":"1"', 'pardakht: callback'] as $part) {
            $this->assertStringContainsString($part, $logs);
        }
    }

    public function test_the_page_that_posts_the_customer_to_a_bank(): void
    {
        $payment = self::started();
        $payment->redirectUrl = 'https://bank.test/pay';
        $this->assertSame('https://bank.test/pay', Pardakht::redirect($payment)->headers->get('Location'));

        $payment->redirectFields = ['RefId' => '"><script>'];
        $page = (string) Pardakht::redirect($payment)->getContent();
        $this->assertStringContainsString('action="https://bank.test/pay"', $page);
        $this->assertStringContainsString('value="&quot;&gt;&lt;script&gt;"', $page);
    }

    public function test_settings_that_are_missing(): void
    {
        $this->gateway('jibit', 'jibit', api_key: 'only this');
        $this->expectExceptionMessage('[jibit] has no secret_key');
        Pardakht::gateways();
    }

    public function test_the_fake_gateway_refuses_production(): void
    {
        $this->gateway('fake', 'fake', enabled: '1');
        $this->app['env'] = 'production';
        $this->expectExceptionMessage('not for production');
        Pardakht::gateways();
    }

    public function test_a_gateway_of_your_own_and_its_failure(): void
    {
        $this->gateway('fake', 'fake', enabled: '1');
        config()->set('pardakht.gateways.fake.fails', Code::VerifyExpired);
        $error = self::fails(fn () => Pardakht::verify(self::started('fake'), null));
        $this->assertSame([Code::VerifyExpired, Status::Failed, Status::Failed], [$error->reason, $error->status, $error->payment?->status]);

        config()->set('pardakht.gateways.mine', ['driver' => \stdClass::class]);
        $this->app->forgetScopedInstances();
        Pardakht::clearResolvedInstances();
        $this->expectExceptionMessage('not a '.Gateways\Driver::class);
        Pardakht::gateways();
    }

    public function test_an_order_of_no_active_gateway(): void
    {
        $error = self::fails(fn () => Pardakht::start(self::order('zibal')));
        $this->assertSame([Code::Unsupported, 'no active gateway has this name'], [$error->reason, $error->bankMessage]);
    }

    public function test_accounts_come_from_the_application_in_each_operation(): void
    {
        $calls = 0;
        $accounts = [
            new GatewayAccount('zibal-1', 'zibal', ['merchant' => 'z1'], priority: 3),
            new GatewayAccount('zarinpal-2', 'zarinpal', ['merchant_id' => 'second'], priority: 2),
            new GatewayAccount('zarinpal-1', 'zarinpal', ['merchant_id' => 'small'], priority: 1, limit: Money::toman(100_000)),
            new GatewayAccount('off', 'nextpay', ['api_key' => 'k'], active: false),
            new GatewayAccount('broken', 'jibit', ['api_key' => 'only this']),
        ];
        Pardakht::gatewaysUsing(function () use (&$accounts, &$calls): array {
            $calls++;

            return $accounts;
        });
        Http::fake(['*' => Http::response(['data' => ['code' => 100, 'authority' => 'A1', 'ref_id' => 7], 'trackId' => 1, 'result' => 100])]);

        $this->assertSame(['zarinpal-1', 'zarinpal-2', 'zibal-1'], array_column(Pardakht::gateways(), 'name'));
        $this->assertSame(1_000_000, Pardakht::gateways()[0]->max?->rials);
        // One for each gateway: the first that takes the amount.
        $this->assertSame(['zarinpal-2', 'zibal-1'], array_column(Pardakht::available(Money::toman(250_000)), 'name'));
        $this->assertSame(['zarinpal-1', 'zibal-1'], array_column(Pardakht::available(Money::toman(5_000)), 'name'));

        $calls = 0;
        $payment = Pardakht::start(self::order(fallback: ['zibal']));
        $this->assertSame(['zarinpal-2', 1], [$payment->gateway, $calls]);
        $this->assertSame('zibal-1', Pardakht::start(self::order('zibal'))->gateway);
        $this->assertSame(Code::AmountOutOfRange, self::fails(fn () => Pardakht::start(self::order('zarinpal-1')))->reason);
        foreach (['off', 'nextpay', 'broken', 'mellat'] as $name) {
            $this->assertSame(Code::Unsupported, self::fails(fn () => Pardakht::start(self::order($name)))->reason);
        }

        // An admin turns the account off, which works at once and keeps its payments.
        $accounts = [new GatewayAccount('zarinpal-2', 'zarinpal', ['merchant_id' => 'changed'], active: false)];
        $this->assertSame([], Pardakht::gateways());
        $this->assertSame('no gateway is active', self::fails(fn () => Pardakht::start(self::order()))->bankMessage);
        $this->assertTrue(Pardakht::verify($payment, self::PAID)->paid());
        $this->assertSame('changed', self::fields(Http::recorded()->last()[0])['merchant_id']);
        // And a payment from before the accounts still has the config.
        $this->assertTrue(Pardakht::verify(new Payment('9', 'zarinpal', Money::rial(1000), token: 'A1'), self::PAID)->paid());
        $this->assertSame('first', self::fields(Http::recorded()->last()[0])['merchant_id']);

        // No accounts, and no resolver, are the config.
        $accounts = [];
        $this->assertSame(['zarinpal'], array_column(Pardakht::gateways(), 'name'));
        Pardakht::gatewaysUsing(null);
        $this->assertSame(['zarinpal'], array_column(Pardakht::gateways(), 'name'));
    }

    public function test_every_gateway_of_the_config_is_a_driver_that_accounts_can_name(): void
    {
        $config = (require dirname(__DIR__).'/config/pardakht.php')['gateways'];
        $this->assertSame(array_column($config, 'driver'), array_values(Gateways::DRIVERS));
        $this->assertSame(array_keys($config), array_keys(Gateways::DRIVERS));
        foreach ($config as $name => $entry) {
            foreach ($entry['driver']::DEFAULTS as $setting => $value) {
                $this->assertSame($entry[$setting], $value, "$name $setting");
            }
        }
    }

    public function test_accounts_that_can_not_be_read(): void
    {
        Pardakht::gatewaysUsing(fn () => throw new RuntimeException('the database is down'));
        $error = self::fails(fn () => Pardakht::start(self::order()));
        $this->assertSame([Code::UnknownError, Status::Failed, 'the database is down'], [$error->reason, $error->status, $error->getPrevious()?->getMessage()]);
        $this->assertSame(Status::Unknown, self::fails(fn () => Pardakht::verify(self::started(), self::PAID))->status);
        Http::assertNothingSent();
    }

    public function test_the_payer_that_a_gateway_enforces(): void
    {
        $this->gateway('fake', 'fake', enabled: '1');
        $payer = new Payer('0012345679', cards: ['6037-9912-3456-1234', '5022291111115995']);
        [$zarinpal, $fake] = Pardakht::gateways();
        $this->assertSame([], $zarinpal->enforces($payer));
        $this->assertSame([PayerCheck::Card], $zarinpal->enforces(new Payer(cards: ['6037991234561234'])));
        $this->assertSame([PayerCheck::NationalCode, PayerCheck::Cards], $fake->enforces($payer));

        $payment = Pardakht::start(new Order('1', Money::toman(250_000), 'https://shop.test/callback', gateway: 'fake', payer: $payer));
        $kept = (string) json_encode($payment);
        $this->assertStringNotContainsString('0012345679', $kept);
        $this->assertStringNotContainsString('6037991234561234', $kept);
        $this->assertSame(PayerMatch::Yes, Pardakht::verify($payment, null)->payerMatched);
        $this->assertNull(Pardakht::verify(self::started('fake'), null)->payerMatched);
    }

    public function test_payer_checks_that_the_gateway_does_not_have(): void
    {
        $this->gateway('jibit', 'jibit', api_key: 'k', secret_key: 's', payer_checks: 'national_code,mobile');
        $this->expectExceptionMessage('payer_checks of the gateway [jibit] can only have national_code,cards');
        Pardakht::gateways();
    }

    public function test_nothing_is_loaded_and_everything_can_be_published(): void
    {
        config()->set('pardakht.store', true);
        (new PardakhtServiceProvider($this->app))->boot();
        $paths = $this->app->make('migrator')->paths();
        $this->assertNotContains(realpath(dirname(__DIR__).'/database/migrations'), array_map('realpath', $paths));
        $this->assertSame(['pardakht-config', 'pardakht-migrations'], array_values(array_filter(ServiceProvider::publishableGroups(), static fn (string $tag): bool => str_starts_with($tag, 'pardakht'))));

        $published = array_map(fn (string $path): string => $this->app->databasePath('migrations/'.basename($path)), glob(dirname(__DIR__).'/database/migrations/*.php') ?: []);
        try {
            $this->artisan('vendor:publish', ['--tag' => 'pardakht-migrations'])->assertSuccessful();
            $this->assertCount(2, array_filter($published, 'file_exists'));
        } finally {
            array_map('unlink', array_filter($published, 'file_exists'));
        }
    }

    public function test_what_tells_who_pays_is_masked(): void
    {
        $this->assertSame(
            ['nationalCode' => '***', 'allowedCards' => ['603799******1234'], 'card_hash' => '***', 'cid' => '***', 'more' => [['key' => 'nationalId', 'value' => '***']]],
            Mask::fields(['nationalCode' => '0012345679', 'allowedCards' => ['6037991234561234'], 'card_hash' => '3BF0', 'cid' => '3BF0', 'more' => [['key' => 'nationalId', 'value' => '0012345679']]]),
        );
    }

    public function test_a_list_of_secrets_is_masked(): void
    {
        $this->assertSame(['tokens' => ['***', ['***']], 'ids' => ['a']], Mask::fields(['tokens' => ['secret-abc', ['secret-def']], 'ids' => ['a']]));
    }

    public function test_requests_are_sent_once(): void
    {
        Http::fake(fn (Request $request) => Http::response('<html>', 502));
        $error = self::fails(fn () => Pardakht::verify(self::started(), self::PAID));
        $this->assertSame([Code::GatewayError, Status::Unknown, 'HTTP 502'], [$error->reason, $error->status, $error->bankCode]);
        Http::assertSentCount(1);
    }
}
