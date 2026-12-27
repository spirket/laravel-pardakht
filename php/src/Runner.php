<?php

namespace Negahi\Pardakht;

use Closure;
use Illuminate\Contracts\Cache\LockTimeoutException;
use Illuminate\Contracts\Cache\Repository as Cache;
use Illuminate\Contracts\Events\Dispatcher;
use Throwable;

/**
 * Does one operation at the payment's gateway, and everything around it that is
 * the same for all gateways.
 *
 * @internal
 */
final class Runner
{
    /** How many seconds a refund or a payout is remembered: 30 days. */
    private const REMEMBERED_FOR = 2_592_000;

    public function __construct(
        private readonly Gateways $gateways,
        private readonly Client $client,
        private readonly Cache $cache,
        private readonly Dispatcher $events,
        private readonly ?Store $store,
    ) {}

    /**
     * @template T of object
     *
     * @param  class-string<T>  $contract  what the gateway must be able to do
     * @param  Closure(T, Info): mixed  $work  changes the payment and the refund
     * @param  Gateways|null  $gateways  what start() and available() asked for before
     *
     * @throws PaymentException
     */
    public function run(Operation $operation, string $contract, Payment $payment, ?Refund $refund, Closure $work, ?Gateways $gateways = null): void
    {
        $this->reach($operation, $contract, $payment->gateway, ['payment_id' => $payment->id], function (object $gateway, Info $info) use ($operation, $payment, $work): void {
            $payment->gateway = $info->name;
            $operation->changes() && $payment->token !== '' // without a token, it has not started
                ? $this->locked(Client::key('lock', $payment->gateway, $payment->token), static fn (): mixed => $work($gateway, $info))
                : $work($gateway, $info);
        }, function (?PaymentException $error, int $ms) use ($operation, $payment, $refund): void {
            if ($error !== null) {
                if ($refund !== null) {
                    $refund->status = $error->status ??= self::refundStatus($error->reason, $operation, $refund->status);
                } else {
                    $payment->status = $error->status ??= self::paymentStatus($error->reason, $operation, $payment->status);
                    if ($error->reason === Code::PayerMismatch) {
                        $payment->payerMatched = PayerMatch::No;
                    }
                }
                $error->payment = $payment;
                $error->refund = $refund;
            }
            $this->record(new OperationFinished($operation, $payment, $refund, $error, $ms));
        }, $gateways, $payment->amount);
    }

    /**
     * Does one operation of a payout.
     *
     * @template T of object
     *
     * @param  class-string<T>  $contract
     * @param  Closure(T): mixed  $work  changes the payout
     *
     * @throws PaymentException
     */
    public function payout(Operation $operation, string $contract, Payout $payout, Closure $work): void
    {
        $this->reach($operation, $contract, $payout->gateway, ['payout_id' => $payout->id], static function (object $gateway, Info $info) use ($payout, $work): void {
            $payout->gateway = $info->name;
            $work($gateway);
        }, function (?PaymentException $error, int $ms) use ($operation, $payout): void {
            if ($error !== null) {
                $payout->status = $error->status ??= self::payoutStatus($error->reason, $operation, $payout->status);
                $error->payout = $payout;
            }
            $this->report($operation, $error, ['amount' => $payout->amount->rials, 'status' => $payout->status->value, 'tracking_code' => $payout->trackingCode, 'duration_ms' => $ms]);
            $this->client->quietly('a listener failed', fn (): mixed => $this->events->dispatch(new PayoutFinished($operation, $payout, $error, $ms)));
        });
    }

    /**
     * Asks a gateway something that no payment has a part in. It is logged without
     * what was asked and answered, because that tells who a person is.
     *
     * @template T of object
     * @template TAnswer
     *
     * @param  class-string<T>  $contract
     * @param  bool  $valid  whether the numbers and dates have the right form
     * @param  Closure(T): TAnswer  $ask
     * @return TAnswer
     *
     * @throws PaymentException
     */
    public function inquire(Operation $operation, string $contract, string $gateway, bool $valid, Closure $ask): mixed
    {
        return $this->reach(
            $operation,
            $contract,
            $gateway,
            [],
            static fn (object $gateway): mixed => $valid ? $ask($gateway) : throw new PaymentException(Code::InvalidRequest, '', "a number or date doesn't have the right form"),
            fn (?PaymentException $error, int $ms) => $this->report($operation, $error, ['duration_ms' => $ms]),
        );
    }

    /**
     * Does work at the gateway with this name, when it can do the operation. The
     * application is asked for its accounts here, once for each operation.
     *
     * @template T of object
     * @template TResult
     *
     * @param  class-string<T>  $contract
     * @param  array<string, string>  $context
     * @param  Closure(T, Info): TResult  $work
     * @param  Closure(PaymentException|null, int): void  $end  gets the error and the duration
     * @return TResult
     *
     * @throws PaymentException
     */
    private function reach(Operation $operation, string $contract, string $name, array $context, Closure $work, Closure $end, ?Gateways $gateways = null, ?Money $amount = null): mixed
    {
        $started = hrtime(true);
        $before = $this->client->context;
        $this->client->context = $context + ['gateway' => $name, 'operation' => $operation->value];
        [$result, $error] = [null, null];
        try {
            $gateways ??= $this->gateways->now();
            $opened = $operation->continues() ? $gateways->of($name) : $gateways->open($name, $amount);
            if ($opened === null) {
                throw new PaymentException(Code::Unsupported, '', $name === '' ? 'no gateway is active' : 'no active gateway has this name');
            }
            [$gateway, $info] = $opened;
            $this->client->context['gateway'] = $name = $info->name;
            if (! $gateway instanceof $contract) {
                throw new PaymentException(Code::Unsupported);
            }
            $result = $work($gateway, $info);
        } catch (Throwable $e) {
            $error = self::standard($e, $operation, $name);
        }
        $end($error, Client::since($started));
        $this->client->context = $before;

        return $error === null ? $result : throw $error;
    }

    /** The error as one of the package. */
    private static function standard(Throwable $e, Operation $operation, string $gateway): PaymentException
    {
        if (! $e instanceof PaymentException) {
            $e = new PaymentException(Code::UnknownError, '', '', null, $e);
        } elseif ($e->reason === Code::GatewayUnreachable && $operation->changes() && $operation !== Operation::Start) {
            $e = new PaymentException(Code::UnknownResult, '', '', null, $e->getPrevious());
        }
        $e->gateway = $gateway;
        $e->operation = $operation;

        return $e;
    }

    private static function paymentStatus(Code $code, Operation $operation, Status $now): Status
    {
        return match (true) {
            $operation === Operation::Start => Status::Failed,
            $operation === Operation::Verify && $code === Code::Canceled => Status::Canceled,
            $operation === Operation::Verify && in_array($code, [Code::NotPaid, Code::VerifyExpired, Code::AmountMismatch, Code::PayerMismatch], true) => Status::Failed,
            in_array($operation, [Operation::Verify, Operation::Settle, Operation::Reverse], true) && $code->uncertain() => Status::Unknown,
            default => $now,
        };
    }

    private static function refundStatus(Code $code, Operation $operation, Status $now): Status
    {
        return match (true) {
            $operation === Operation::Refund && ($code->uncertain() || $code === Code::DuplicateOrder) => Status::Unknown,
            $operation === Operation::Refund && $code !== Code::InProgress, $code === Code::RefundNotFound => Status::Failed,
            default => $now,
        };
    }

    private static function payoutStatus(Code $code, Operation $operation, Status $now): Status
    {
        return match (true) {
            $code->uncertain() && $operation !== Operation::PayoutStatus, $operation === Operation::Payout && $code === Code::DuplicateOrder => Status::Unknown,
            $operation === Operation::Payout && $code !== Code::InProgress, $operation === Operation::PayoutStatus && $code === Code::NotFound => Status::Failed,
            default => $now,
        };
    }

    /**
     * Runs work while no other request changes the payment or the payout.
     *
     * @param  Closure(): mixed  $work
     */
    public function locked(string $key, Closure $work): void
    {
        $timeout = $this->client->timeout;
        $lock = null;
        try {
            // A cache store without locks throws here.
            $lock = $this->cache->lock($key, 6 * $timeout); // @phpstan-ignore method.notFound
            $lock->block($timeout);
        } catch (LockTimeoutException $e) {
            throw new PaymentException(Code::InProgress, previous: $e);
        } catch (Throwable $e) {
            // Gateways refuse most repeats themselves, so a cache that is down
            // must not keep a paid order from its money.
            $this->client->log('error', 'no lock', ['error' => $e->getMessage()]);
            $lock = null;
        }
        try {
            $work();
        } finally {
            $this->client->quietly('not unlocked', static fn (): mixed => $lock?->release());
        }
    }

    /**
     * Sends money out, and never the same money twice: most gateways don't get the
     * application's id of a refund, so they can't know a repeat. A repeat gets the
     * answer of the first, or Code::UnknownResult when that was lost. It runs
     * inside locked().
     *
     * @param  Closure(Refund|Payout): bool  $same  whether a repeat is one
     * @param  Closure(): mixed  $send  changes the refund or the payout
     */
    public function once(string $key, ?Payment $payment, Refund|Payout $what, Closure $same, Closure $send): void
    {
        $before = $this->client->quietly('no cache', fn (): mixed => $this->cache->get($key));
        if (! is_array($before) && $payment !== null && $what instanceof Refund) {
            $before = $this->client->quietly('no events', fn (): ?array => $this->store?->refund($payment, $what));
        }
        if (is_array($before)) {
            $sent = $what::fromArray($before['sent']);
            if (! $same($sent)) {
                throw new PaymentException(Code::DuplicateOrder, '', 'the id was used before with another amount or receiver');
            }
            [$what->status, $what->trackingCode] = [$sent->status, $sent->trackingCode];
            if ($what instanceof Payout) {
                $what->reference = $sent->reference;
            }
            if (! $before['answered']) {
                throw new PaymentException(Code::UnknownResult, '', 'it was sent before, and the answer was lost');
            }

            return;
        }

        $this->remember($key, $what, false);
        try {
            $send();
        } catch (Throwable $e) {
            self::certain($e) ? $this->unremember($key) : $this->remember($key, $what, false);

            throw $e;
        }
        $this->remember($key, $what, true);
    }

    /** Whether the gateway surely did nothing. */
    private static function certain(Throwable $e): bool
    {
        return $e instanceof PaymentException && $e->status !== Status::Unknown && ! $e->reason->uncertain()
            && ! in_array($e->reason, [Code::GatewayUnreachable, Code::DuplicateOrder, Code::InProgress], true);
    }

    public function remember(string $key, Refund|Payout $what, bool $answered): void
    {
        $this->client->quietly('not remembered', fn (): bool => $this->cache->put($key, ['sent' => $what->toArray(), 'answered' => $answered], self::REMEMBERED_FOR));
    }

    public function unremember(string $key): void
    {
        $this->client->quietly('not forgotten', fn (): bool => $this->cache->forget($key));
    }

    /** Logs, stores, and announces an operation. None of them can make a payment fail that went well. */
    private function record(OperationFinished $event): void
    {
        [$payment, $refund] = [$event->payment, $event->refund];
        $context = ['amount' => $payment->amount->rials, 'status' => $payment->status->value, 'tracking_code' => $payment->trackingCode, 'duration_ms' => $event->durationMs];
        if ($refund !== null) {
            $context += ['refund_id' => $refund->id, 'refund_amount' => $refund->amount->rials, 'refund_status' => $refund->status->value];
        }
        $this->report($event->operation, $event->error, $context);

        if ($event->operation !== Operation::Eligible) {
            $this->client->quietly('not stored', fn (): mixed => $this->store?->add($event));
            $this->client->quietly('a listener failed', fn (): mixed => $this->events->dispatch($event));
        }
    }

    /** @param  array<string, mixed>  $context */
    private function report(Operation $operation, ?PaymentException $error, array $context): void
    {
        if ($error !== null) {
            $context += ['error' => $error->reason->value, 'bank_code' => $error->bankCode, 'bank_message' => Mask::text($error->bankMessage)];
            if ($error->getPrevious() !== null) {
                $context['cause'] = Mask::text($error->getPrevious()->getMessage());
            }
        }
        $level = match (true) {
            $error === null, in_array($error->reason, [Code::Canceled, Code::NotPaid, Code::InProgress], true) => 'info',
            $error->status === Status::Unknown => 'error',
            default => 'warning',
        };
        $this->client->log($level, $operation->value.($error === null ? '' : ' failed'), $context);
    }
}
