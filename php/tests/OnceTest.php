<?php

namespace Negahi\Pardakht\Tests;

use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Status;

final class OnceTest extends TestCase
{
    private const TAKEN = ['transferId' => 'tr-1'];

    /** What a refund became, its code, and how often the gateway got one. */
    private static function refund(int $rials = 500_000, string $id = 'r1'): array
    {
        $payment = new Payment('1', 'jibit', Money::rial(1_000_000), Status::Paid, token: '3301');
        try {
            [$refund, $code] = [Pardakht::refund($payment, new Refund($id, Money::rial($rials))), null];
        } catch (PaymentException $e) {
            [$refund, $code] = [$e->refund, $e->reason];
        }

        return [$refund?->status, $refund?->trackingCode, $code, Http::recorded(static fn (Request $request): bool => str_ends_with($request->url(), '/purchases/refund'))->count()];
    }

    private function jibit(mixed ...$answers): void
    {
        $this->gateway('jibit', 'jibit', api_key: 'k', secret_key: 's');
        Http::fake([
            '*/tokens' => Http::response(['accessToken' => 'T']),
            '*/refunds/*' => Http::response(['transfers' => []]),
            '*/purchases/refund' => static function () use (&$answers) {
                $answer = array_shift($answers);

                return $answer === null ? throw new ConnectionException : Http::response(...$answer);
            },
        ]);
    }

    public function test_a_refund_is_sent_once(): void
    {
        $this->jibit([self::TAKEN], [self::TAKEN]);
        $this->assertSame([Status::RefundPending, 'tr-1', null, 1], self::refund());
        $this->assertSame([Status::RefundPending, 'tr-1', null, 1], self::refund());
        $this->assertSame([Status::Unknown, '', Code::DuplicateOrder, 1], self::refund(1000));
        $this->assertSame([Status::RefundPending, 'tr-1', null, 2], self::refund(1000, 'r2'));
    }

    public function test_a_lost_refund_goes_again_only_when_it_did_not_arrive(): void
    {
        $this->jibit(null, [self::TAKEN]);
        // Http doesn't record a request without an answer.
        $this->assertSame([Status::Unknown, '', Code::UnknownResult], array_slice(self::refund(), 0, 3));
        $this->assertSame([Status::Unknown, '', Code::UnknownResult], array_slice(self::refund(), 0, 3));
        try {
            Pardakht::refundStatus(new Payment('1', 'jibit', Money::rial(1_000_000), Status::Paid, token: '3301'), new Refund('r1', Money::rial(500_000)));
            $this->fail();
        } catch (PaymentException $e) {
            $this->assertSame(Code::RefundNotFound, $e->reason);
        }
        $this->assertSame([Status::RefundPending, 'tr-1', null], array_slice(self::refund(), 0, 3));
    }

    public function test_a_refused_refund_can_go_again(): void
    {
        $this->jibit([['errors' => [['code' => 'balances.not_enough']]], 400], [self::TAKEN]);
        $this->assertSame([Status::Failed, '', Code::RefundFailed, 1], self::refund());
        $this->assertSame([Status::RefundPending, 'tr-1', null, 2], self::refund());
    }

    public function test_a_payout_is_sent_once(): void
    {
        $this->gateway('aqayepardakht', 'aqayepardakht', pin: 'p', account: 'a', code: 'c');
        $sent = 0;
        Http::fake(static function () use (&$sent): never {
            $sent++;

            throw new ConnectionException;
        });
        foreach ([1, 2] as $_) {
            try {
                Pardakht::sendPayout(new Payout('p1', 'aqayepardakht', Money::toman(1000), 'IR820540102680020817909002'));
                $this->fail();
            } catch (PaymentException $e) {
                $this->assertSame([Code::UnknownResult, Status::Unknown], [$e->reason, $e->payout?->status]);
            }
        }
        $this->assertSame(1, $sent);
    }
}
