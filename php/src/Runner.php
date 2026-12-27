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
     * @param  Closure(T): mixed  $work  changes the payment and the refund
     *
     * @throws PaymentException
     */
    public function run(Operation $operation, string $contract, Payment $payment, ?Refund $refund, Closure $work): void
    {
        $started = hrtime(true);
        $before = $this->client->context;
        $this->client->context = ['payment_id' => $payment->id, 'gateway' => $payment->gateway, 'operation' => $operation->value];
        $error = null;
        try {
            $gateway = $this->gateways->find($payment->gateway);
            if (! $gateway instanceof $contract) {
                throw new PaymentException(Code::Unsupported, '', $gateway === null ? 'no gateway has this name' : '');
            }
            $operation->changes() ? $this->locked($payment, static fn (): mixed => $work($gateway)) : $work($gateway);
        } catch (Throwable $e) {
            $error = $this->standard($e, $operation, $payment, $refund);
        }
        $this->record(new OperationFinished($operation, $payment, $refund, $error, Client::since($started)));
        $this->client->context = $before;

        if ($error !== null) {
            throw $error;
        }
    }

    /** The error as one of the package, with the status that the payment or the refund has after it. */
    private function standard(Throwable $e, Operation $operation, Payment $payment, ?Refund $refund): PaymentException
    {
        if (! $e instanceof PaymentException) {
            $e = new PaymentException(Code::UnknownError, '', '', null, $e);
        } elseif ($e->reason === Code::GatewayUnreachable && $operation->changes() && $operation !== Operation::Start) {
            $e = new PaymentException(Code::UnknownResult, '', '', null, $e->getPrevious());
        }
        if ($refund !== null) {
            $refund->status = $e->status ??= self::refundStatus($e->reason, $operation, $refund->status);
        } else {
            $payment->status = $e->status ??= self::paymentStatus($e->reason, $operation, $payment->status);
        }
        $e->gateway = $payment->gateway;
        $e->operation = $operation;
        $e->payment = $payment;
        $e->refund = $refund;

        return $e;
    }

    private static function paymentStatus(Code $code, Operation $operation, Status $now): Status
    {
        return match (true) {
            $operation === Operation::Start => Status::Failed,
            $operation === Operation::Verify && $code === Code::Canceled => Status::Canceled,
            $operation === Operation::Verify && in_array($code, [Code::NotPaid, Code::VerifyExpired, Code::AmountMismatch], true) => Status::Failed,
            in_array($operation, [Operation::Verify, Operation::Settle, Operation::Reverse], true) && $code->uncertain() => Status::Unknown,
            default => $now,
        };
    }

    private static function refundStatus(Code $code, Operation $operation, Status $now): Status
    {
        return match (true) {
            $operation === Operation::Refund && $code->uncertain() => Status::Unknown,
            $operation === Operation::Refund && $code !== Code::InProgress, $code === Code::RefundNotFound => Status::Failed,
            default => $now,
        };
    }

    /**
     * Runs work while no other request changes the payment.
     *
     * @param  Closure(): mixed  $work
     */
    private function locked(Payment $payment, Closure $work): void
    {
        if ($payment->token === '') { // it has not started
            $work();

            return;
        }
        $timeout = $this->client->timeout;
        $lock = null;
        try {
            // A cache store without locks throws here.
            $lock = $this->cache->lock(Client::key('lock', $payment->gateway, $payment->token), 6 * $timeout); // @phpstan-ignore method.notFound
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

    /** Logs, stores, and announces an operation. None of them can make a payment fail that went well. */
    private function record(OperationFinished $event): void
    {
        [$payment, $refund, $error] = [$event->payment, $event->refund, $event->error];
        $context = ['amount' => $payment->amount->rials, 'status' => $payment->status->value, 'tracking_code' => $payment->trackingCode, 'duration_ms' => $event->durationMs];
        if ($refund !== null) {
            $context += ['refund_id' => $refund->id, 'refund_amount' => $refund->amount->rials, 'refund_status' => $refund->status->value];
        }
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
        $this->client->log($level, $event->operation->value.($error === null ? '' : ' failed'), $context);

        if ($event->operation !== Operation::Eligible) {
            $this->client->quietly('not stored', fn (): mixed => $this->store?->add($event));
            $this->client->quietly('a listener failed', fn (): mixed => $this->events->dispatch($event));
        }
    }
}
