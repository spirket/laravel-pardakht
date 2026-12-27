<?php

namespace Negahi\Pardakht\Tests;

use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Request;
use Illuminate\Log\Events\MessageLogged;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Http;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Kind;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Operation;
use Negahi\Pardakht\Order;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;
use Negahi\Pardakht\PayoutFinished;
use Negahi\Pardakht\Status;

final class ServicesTest extends TestCase
{
    private const IBAN = 'IR040620000000203505282003';

    public function test_the_refresh_token_of_vandar_rotates(): void
    {
        $this->gateway('vandar', 'vandar', business: 'shop', refresh_token: 'first');
        [$refresh, $valid, $sent] = [['first', 'second', 'third'], '', []];
        Http::fake([
            '*/refreshtoken' => function (Request $request) use ($refresh, &$valid, &$sent) {
                $sent[] = $request->data()['refreshtoken'];
                $next = $refresh[count($sent)];
                $valid = "access of $next";

                return Http::response(['access_token' => $valid, 'refresh_token' => $next, 'expires_in' => 432000]);
            },
            '*/balance' => function (Request $request) use (&$valid) {
                return $request->hasHeader('Authorization', "Bearer $valid")
                    ? Http::response(['data' => ['wallet_deductible_amount' => 5]])
                    : Http::response([], 401);
            },
        ]);

        $this->assertTrue(Pardakht::balanceOf('vandar')->equals(Money::toman(5)));
        Pardakht::balanceOf('vandar');
        $valid = 'another'; // the access token ends early
        Pardakht::balanceOf('vandar');
        $this->assertSame(['first', 'second'], $sent);
    }

    public function test_logs_do_not_tell_who_a_person_is(): void
    {
        config()->set('pardakht.log_bodies', true);
        $this->gateway('jibit', 'jibit', inquiry_api_key: 'k3y', inquiry_secret_key: 's3cret');
        $this->gateway('nextpay', 'nextpay', wid: 'w1d', auth: 'auth-secret', inquiry_api: '1nquiry');
        $this->gateway('aqayepardakht', 'aqayepardakht', pin: 'shop-pin', account: 'acc0unt', code: 'c0de');
        $logs = '';
        Event::listen(function (MessageLogged $e) use (&$logs): void {
            $logs .= "$e->level $e->message ".json_encode($e->context, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES)."\n";
        });
        Http::fake([
            '*/tokens/generate' => Http::response(['accessToken' => 'T0KEN-VALUE']),
            '*/services/postal*' => Http::response(['code' => '1894156963', 'addressInfo' => ['postalCode' => '1894156963', 'address' => 'خیابان زنهاری', 'street' => 'زنهاری']]),
            '*/services/foreigners/*' => Http::response(['fida' => '0111111111', 'foreignerIdentityInfo' => ['firstName' => 'سیدحمزه', 'lastName' => 'وحدت', 'ancestorName' => 'جان علی']]),
            '*/services/identity/legal*' => Http::response(['nationalCode' => '10101234567', 'legalIdentityInfo' => ['name' => 'الکترونیک شمال', 'signatureInfo' => 'دو نفر', 'members' => [['lastName' => 'میرسپاسی']]]]),
            '*/services/identity*' => Http::response(['nationalCode' => '0011111111', 'birthDate' => '13700131', 'identityInfo' => ['firstName' => 'الناز', 'lastName' => 'نوروزی', 'fatherName' => 'رضا']]),
            '*/getmoney' => Http::response(['status' => 'success', 'money' => 5]),
            '*/get_balance' => Http::response(['code' => 200, 'withdrawableBalanceIRR' => 50]),
            '*/sabtahval' => Http::response(['code' => 200, 'data' => ['match' => true, 'national_id' => '0011111111', 'jalali_birth' => '13700131', 'first_name' => 'الناز']]),
            '*' => Http::response(['number' => '6362141142165890', 'ibanInfo' => ['iban' => self::IBAN, 'depositNumber' => '0203505282003', 'owners' => [['firstName' => 'الناز', 'lastName' => 'نوروزی']]]]),
        ]);

        Pardakht::accountOf('jibit', '6362141142165890');
        Pardakht::accountOf('jibit', self::IBAN);
        Pardakht::identityOf('jibit', '0011111111', '13700131');
        Pardakht::addressOf('jibit', '1894156963');
        Pardakht::foreignerOf('jibit', '0111111111');
        Pardakht::signersOf('jibit', '10101234567');
        Pardakht::identityOf('nextpay', '0011111111', '13700131');
        Pardakht::balanceOf('nextpay');
        Pardakht::balanceOf('aqayepardakht');

        foreach (['k3y', 's3cret', 'w1d', 'auth-secret', '1nquiry', 'acc0unt', 'c0de', 'T0KEN-VALUE', '6362141142165890', '0620000000203505282003', '0203505282003', '0011111111', '13700131', '1894156963', 'الناز', 'نوروزی', 'رضا', 'زنهاری', 'سیدحمزه', 'وحدت', 'جان علی', '0111111111', '10101234567', 'میرسپاسی', 'الکترونیک', 'دو نفر'] as $secret) {
            $this->assertStringNotContainsString($secret, $logs);
        }
        $this->assertStringContainsString('636214******5890', $logs);
        $this->assertStringContainsString('pardakht: account', $logs);
    }

    public function test_payouts_have_their_own_event(): void
    {
        $this->gateway('vandar', 'vandar', business: 'shop', refresh_token: 'first');
        Event::fake([PayoutFinished::class]);
        Http::fake(static fn () => throw new ConnectionException('lost'));

        $payout = new Payout('p1', 'vandar', Money::toman(5000), self::IBAN, 'GDDS');
        try {
            Pardakht::sendPayout($payout);
            $this->fail('nothing was thrown');
        } catch (PaymentException $e) {
            $this->assertSame([Code::UnknownResult, Status::Unknown], [$e->reason, $e->payout?->status]);
        }
        $this->assertSame(Status::Pending, $payout->status); // it is not changed
        Event::assertDispatched(static fn (PayoutFinished $e): bool => $e->operation === Operation::Payout && $e->payout->status === Status::Unknown);
    }

    public function test_a_company_without_settings_for_payments_is_not_on_the_checkout_page(): void
    {
        $this->gateway('vandar', 'vandar', business: 'shop', refresh_token: 'first');
        $this->gateway('fake', 'fake', enabled: '1');

        $this->assertSame(Kind::Services, Pardakht::gateways()[0]->kind);
        $this->assertSame(['fake'], array_column(Pardakht::available(Money::toman(5000)), 'name'));
        $this->assertSame('fake', Pardakht::start(new Order('1', Money::toman(5000), 'https://shop.test/callback'))->gateway);
    }

    public function test_half_of_the_settings_of_a_service(): void
    {
        $this->gateway('jibit', 'jibit', api_key: 'k', secret_key: 's', inquiry_api_key: 'k');
        $this->expectExceptionMessage('[jibit] has no inquiry_secret_key');
        Pardakht::gateways();
    }
}
