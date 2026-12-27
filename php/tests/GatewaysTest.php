<?php

namespace Negahi\Pardakht\Tests;

use DateTimeImmutable;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Http;
use Negahi\Pardakht\Contracts\Data;
use Negahi\Pardakht\Customer;
use Negahi\Pardakht\Delivery;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Item;
use Negahi\Pardakht\ItemKind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\Payer;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;
use Negahi\Pardakht\Person;
use Negahi\Pardakht\Refund;
use PHPUnit\Framework\Attributes\DataProvider;

/** Runs the files of testdata, which Go, Rust, and PHP all pass. */
final class GatewaysTest extends TestCase
{
    /** @return iterable<string, array{array<string, mixed>, array<string, mixed>}> */
    public static function cases(): iterable
    {
        foreach (glob(dirname(__DIR__, 2).'/testdata/*.json') ?: [] as $file) {
            $suite = json_decode((string) file_get_contents($file), true, 512, JSON_THROW_ON_ERROR);
            foreach ($suite['cases'] as $case) {
                yield basename($file, '.json').': '.$case['name'] => [$suite, $case];
            }
        }
    }

    /**
     * @param  array<string, mixed>  $suite
     * @param  array<string, mixed>  $case
     */
    #[DataProvider('cases')]
    public function test_gateway(array $suite, array $case): void
    {
        $settings = [];
        foreach ($suite['env'] as $name => $value) {
            $settings[strtolower(substr($name, strlen($suite['gateway']) + 1))] = $value;
        }
        $this->gateway($suite['gateway'], $suite['gateway'], ...$settings);

        $payment = Payment::fromArray(($case['payment'] ?? []) + $suite['payment']);
        $callback = array_key_exists('callback', $case) ? $case['callback'] : $suite['callback'];
        $refund = isset($case['refund']) ? Refund::fromArray($case['refund']) : null;
        $payout = isset($case['payout']) ? Payout::fromArray($case['payout']) : null;
        if (isset($case['payout_extra'])) {
            $payout->extra = $case['payout_extra'];
        }
        [$gateway, $ask] = [$suite['gateway'], $case['ask'] ?? []];

        [$expected, $logins] = [$case['http'] ?? [], 0];
        Http::fake(function (Request $request) use (&$expected, &$logins, $suite, $case) {
            if (isset($suite['login']) && ! ($case['no_login'] ?? false) && $request->url() === $suite['login']['url']) {
                $logins++;

                return Http::response($suite['login']['answer']);
            }
            $next = array_shift($expected);
            $this->assertNotNull($next, 'sent '.$request->url().', and expected nothing');
            $this->assertSame([$next['method'] ?? 'POST', $next['url']], [$request->method(), $request->url()]);
            foreach ($next['headers'] ?? [] as $name => $value) {
                $this->assertTrue($request->hasHeader($name, $value), "no header $name: $value");
            }
            $this->assertContainsAll($next['sent'] ?? [], self::fields($request), 'sent');
            $this->assertStringContainsString($next['sent_text'] ?? '', $request->body());
            if ($next['lost'] ?? false) {
                throw new ConnectionException('lost');
            }

            return Http::response($next['answer'], $next['http_status'] ?? 200, $next['answer_headers'] ?? []);
        });

        if ($case['cached_login'] ?? false) {
            // Another request filled the cache with a token that has ended.
            [$http, $expected] = [$expected, [['url' => $expected[0]['url'], 'answer' => ['result' => ['status' => 9004]]]]];
            rescue(static fn () => Pardakht::verify($payment, $callback), report: false);
            $expected = $http;
        }

        $error = null;
        try {
            $result = match ($case['operation']) {
                'start' => Pardakht::start(self::order($case['order'] ?? $suite['order'])),
                'verify' => Pardakht::verify($payment, $callback),
                'settle' => Pardakht::settle($payment),
                'reverse' => Pardakht::reverse($payment),
                'status' => Pardakht::status($payment),
                'update' => Pardakht::update($payment, self::order($case['order'])),
                'refund' => Pardakht::refund($payment, $refund),
                'refund_status' => Pardakht::refundStatus($payment, $refund),
                'deliver' => self::deliver($payment, $case['delivery']),
                'payout' => Pardakht::sendPayout($payout),
                'payout_status' => Pardakht::payoutStatus($payout),
                'cancel_payout' => Pardakht::cancelPayout($payout),
                'balance' => new Collection(['balance' => Pardakht::balanceOf($gateway)->rials]),
                'account' => Pardakht::accountOf($gateway, $ask['card_or_iban']),
                'match' => Pardakht::match($gateway, new Person(
                    $ask['national_code'] ?? '', $ask['mobile'] ?? '', $ask['card'] ?? '', $ask['iban'] ?? '', $ask['birth_date'] ?? '', $ask['first_name'] ?? '', $ask['last_name'] ?? '', $ask['company_id'] ?? '',
                )),
                'identity' => Pardakht::identityOf($gateway, $ask['national_code'], $ask['birth_date']),
                'address' => Pardakht::addressOf($gateway, $ask['postal_code']),
                'photos' => Pardakht::photosOf($gateway, $ask['national_code'], $ask['birth_date']),
                'foreigner' => Pardakht::foreignerOf($gateway, $ask['fida']),
                'company' => Pardakht::companyOf($gateway, $ask['national_id']),
                'signers' => Pardakht::signersOf($gateway, $ask['national_id']),
            };
        } catch (PaymentException $e) {
            [$error, $result] = [$e, $e->refund ?? $e->payment ?? $e->payout];
        }

        $this->assertSame([], $expected, 'did not send all');
        if ($case['cached_login'] ?? false) {
            $this->assertSame(2, $logins);
        }
        if (! isset($case['error'])) {
            $this->assertNull($error, (string) $error);
        } else {
            $this->assertNotNull($error, 'nothing was thrown');
            $this->assertContainsAll($case['error'], [
                'code' => $error->reason->value,
                'status' => $error->status?->value,
                'bank_code' => $error->bankCode,
                'bank_message' => $error->bankMessage,
            ], 'error');
            $this->assertSame([$suite['gateway'], $case['operation']], [$error->gateway, $error->operation?->value]);
            $this->assertSame($error->status, $result?->status);
        }
        $this->assertContainsAll($case['expect'] ?? [], $result?->toArray(), 'result');
        if ($result instanceof Data) {
            $this->assertSame($result->toArray(), $result::fromArray($result->toArray())->toArray());
        }
    }

    /** @param  array<string, mixed>  $delivery */
    private static function deliver(Payment $payment, array $delivery): Payment
    {
        Pardakht::deliver($payment, new Delivery($delivery['invoice'], $delivery['products'] ?? [], new DateTimeImmutable('@'.$delivery['at'])));

        return $payment;
    }

    /** @param  array<string, mixed>  $data */
    private static function order(array $data): Order
    {
        $customer = $data['customer'] ?? [];
        if (isset($customer['postal_code'])) {
            $customer['postalCode'] = $customer['postal_code'];
            unset($customer['postal_code']);
        }

        return new Order(
            id: $data['id'] ?? '1',
            amount: Money::rial($data['amount']),
            callbackUrl: $data['callback_url'] ?? '',
            description: $data['description'] ?? '',
            customer: new Customer(...$customer),
            items: array_map(static fn (array $item): Item => new Item(
                $item['id'], $item['name'] ?? '', Money::rial($item['price']), $item['count'], $item['category'] ?? '', $item['brand'] ?? '', ItemKind::from($item['kind'] ?? 0),
            ), $data['items'] ?? []),
            discount: Money::rial($data['discount'] ?? 0),
            tax: Money::rial($data['tax'] ?? 0),
            shipping: Money::rial($data['shipping'] ?? 0),
            payer: new Payer($data['payer']['national_code'] ?? '', $data['payer']['mobile'] ?? '', $data['payer']['cards'] ?? []),
        );
    }

    /** Checks that got has all of want. */
    private function assertContainsAll(mixed $want, mixed $got, string $path): void
    {
        if ($want === []) {
            return;
        }
        if (! is_array($want)) {
            // A form has every number as text.
            $this->assertSame($want, $got, $path);

            return;
        }
        $this->assertIsArray($got, $path);
        foreach ($want as $name => $value) {
            $this->assertContainsAll($value, $got[$name] ?? null, "$path.$name");
        }
    }
}
