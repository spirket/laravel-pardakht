<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Cache\Repository as Cache;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response as Page;
use Illuminate\Support\Collection;
use LogicException;
use Negahi\Pardakht\Contracts\ChecksEligibility;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Delivers;
use Negahi\Pardakht\Contracts\Gateway;
use Negahi\Pardakht\Contracts\Refunds;
use Negahi\Pardakht\Contracts\Reverses;
use Negahi\Pardakht\Contracts\Settles;
use Negahi\Pardakht\Contracts\Updates;

/**
 * The actions, which change something at a gateway, and then the queries, which
 * don't. None of them changes the payment that you give it; they return the new
 * one, or throw a PaymentException that has it.
 */
final class Pardakht
{
    /** @internal */
    public function __construct(
        private readonly Gateways $gateways,
        private readonly Runner $runner,
        private readonly Client $client,
        private readonly Cache $cache,
        private readonly ?Store $store,
        private readonly ?string $default,
    ) {}

    /**
     * Registers a payment at the order's gateway. Save the payment before you
     * send the customer to it with redirect().
     *
     * When it fails and the order has a fallback, those gateways are tried. The
     * payment tells which one took it, and the exception is the last gateway's.
     *
     * @throws PaymentException
     */
    public function start(Order $order): Payment
    {
        $names = [$order->gateway ?? $this->default ?? (string) array_key_first($this->gateways->all()), ...$order->fallback];
        $last = array_key_last($names);
        foreach ($names as $i => $name) {
            $payment = new Payment($order->id, $name, $order->amount);
            try {
                $this->runner->run(Operation::Start, Gateway::class, $payment, null, static function (Gateway $gateway) use ($order, $payment): void {
                    $order->check();
                    if (! $gateway->info()->takes($order->amount)) {
                        throw new PaymentException(Code::AmountOutOfRange);
                    }
                    $gateway->start($order, $payment);
                });

                return $payment;
            } catch (PaymentException $e) {
                if ($i === $last) {
                    throw $e;
                }
            }
        }

        throw new LogicException; // the last gateway returned or threw
    }

    /** Sends the customer to the gateway. Some banks need a posted form, which the page sends by itself. */
    public function redirect(Payment $payment): RedirectResponse|Page
    {
        if ($payment->redirectFields === []) {
            return new RedirectResponse($payment->redirectUrl);
        }
        $fields = '';
        foreach ($payment->redirectFields as $name => $value) {
            $fields .= '<input type="hidden" name="'.e($name).'" value="'.e($value)."\">\n";
        }
        $url = e($payment->redirectUrl);

        // The button is for browsers and policies that don't run the script.
        return new Page(<<<HTML
            <!DOCTYPE html>
            <html lang="fa" dir="rtl">
            <head><meta charset="utf-8"><title>انتقال به درگاه پرداخت</title></head>
            <body>
            <form method="POST" action="$url">
            $fields<button>انتقال به درگاه پرداخت</button>
            </form>
            <script>document.forms[0].submit()</script>
            </body>
            </html>
            HTML);
    }

    /**
     * Asks the gateway for the money after the customer comes back. The money is
     * certain only when nothing is thrown. Give it the payment as you saved it
     * when it started, never an amount from the callback.
     *
     * It is safe to call again. A payment that is already verified comes back
     * with alreadyVerified, and two calls at once wait for each other. When the
     * status is Unknown, call it again from a job, with a null callback when you
     * no longer have it.
     *
     * @param  Request|array<string, mixed>|null  $callback
     *
     * @throws PaymentException
     */
    public function verify(Payment $payment, Request|array|null $callback): Payment
    {
        $payment = clone $payment;
        if ($payment->paid()) {
            $payment->alreadyVerified = true;

            return $payment;
        }
        $fields = $callback instanceof Request ? $callback->input() : $callback;
        $this->runner->run(Operation::Verify, Gateway::class, $payment, null, function (Gateway $gateway) use ($payment, $fields): void {
            $this->client->log('info', 'callback', ['callback' => Mask::fields($fields ?? [])]);
            if ($payment->status === Status::Reversed || $payment->token === '') {
                throw new PaymentException(Code::InvalidState, '', "the payment can't be verified");
            }

            $key = self::verifiedKey($payment);
            $done = $this->client->quietly('no cache', fn (): mixed => $this->cache->get($key));
            if (is_array($done) && $done['id'] === $payment->id && $done['amount'] === $payment->amount->rials) {
                foreach (get_object_vars(Payment::fromArray($done)) as $name => $value) {
                    $payment->{$name} = $value;
                }
                $payment->alreadyVerified = true;

                return;
            }
            $gateway->verify($payment, $fields === null ? null : new Callback($fields));
            $this->client->quietly('not cached', fn (): bool => $this->cache->put($key, $payment->toArray(), 86400));
        });

        return $payment;
    }

    /**
     * Takes a verified payment to the shop's account. Gateways that settle by
     * themselves have nothing to do here, so call it after every verify().
     *
     * @throws PaymentException
     */
    public function settle(Payment $payment): Payment
    {
        $payment = clone $payment;
        if ($payment->status !== Status::Paid) {
            $this->runner->run(Operation::Settle, Settles::class, $payment, null, static fn (Settles $gateway) => $gateway->settle($payment));
        }

        return $payment;
    }

    /**
     * Undoes a whole payment before the bank settles it, which most gateways
     * allow only for some minutes.
     *
     * @throws PaymentException
     */
    public function reverse(Payment $payment): Payment
    {
        $payment = clone $payment;
        $this->runner->run(Operation::Reverse, Reverses::class, $payment, null, function (Reverses $gateway) use ($payment): void {
            $this->forget($payment);
            $gateway->reverse($payment);
        });

        return $payment;
    }

    /**
     * Gives back all or a part of a payment. A refund takes time at most
     * gateways: it stays RefundPending until refundStatus() says otherwise. When
     * the answer is lost, ask refundStatus() before you send the same refund
     * again.
     *
     * @throws PaymentException
     */
    public function refund(Payment $payment, Refund $refund): Refund
    {
        $refund = clone $refund;
        $this->runner->run(Operation::Refund, Refunds::class, clone $payment, $refund, static function (Refunds $gateway) use ($payment, $refund): void {
            if ($refund->id === '' || $refund->amount->rials <= 0) {
                throw new PaymentException(Code::InvalidRequest, '', 'the refund needs an id and an amount');
            }
            if ($refund->amount->rials > $payment->amount->rials) {
                throw new PaymentException(Code::RefundExceedsPayment);
            }
            $gateway->refund($payment, $refund);
        });

        return $refund;
    }

    /**
     * Tells the gateway that the customer has the goods. Some credit services
     * pay the shop only after it.
     *
     * @throws PaymentException
     */
    public function deliver(Payment $payment, Delivery $delivery): void
    {
        $payment = clone $payment;
        $this->runner->run(Operation::Deliver, Delivers::class, $payment, null, static fn (Delivers $gateway) => $gateway->deliver($payment, $delivery));
    }

    /**
     * Lowers a settled credit payment to a new order, after the customer sends
     * some items back. The order has the items that are left.
     *
     * @throws PaymentException
     */
    public function update(Payment $payment, Order $order): Payment
    {
        $payment = clone $payment;
        $this->runner->run(Operation::Update, Updates::class, $payment, null, function (Updates $gateway) use ($payment, $order): void {
            $order->check(needsCallback: false);
            $gateway->update($payment, $order);
            $payment->amount = $order->amount;
            $this->forget($payment);
        });

        return $payment;
    }

    /** @return list<Info> the gateways that the config has settings for */
    public function gateways(): array
    {
        return array_map(static fn (Gateway $gateway): Info => $gateway->info(), array_values($this->gateways->all()));
    }

    /**
     * The gateways that take the amount, for a checkout page. It asks the
     * services that decide by themselves, and leaves out those that refuse or
     * don't answer in 5 seconds.
     *
     * @return list<Info>
     */
    public function available(Money $amount): array
    {
        $timeout = $this->client->timeout;
        $this->client->timeout = min(5, $timeout);
        $available = [];
        foreach ($this->gateways->all() as $name => $gateway) {
            $info = $gateway->info();
            if (! $info->takes($amount)) {
                continue;
            }
            if ($gateway instanceof ChecksEligibility) {
                $note = new Eligibility(false);
                try {
                    $this->runner->run(Operation::Eligible, ChecksEligibility::class, new Payment('', $name, $amount), null, static function (ChecksEligibility $gateway) use (&$note, $amount): void {
                        $note = $gateway->eligible($amount);
                    });
                } catch (PaymentException) {
                    // It is in the log, and the service is left out.
                }
                if (! $note->eligible) {
                    continue;
                }
                $info = $info->with($note);
            }
            $available[] = $info;
        }
        $this->client->timeout = $timeout;

        return $available;
    }

    /**
     * Asks the gateway where a payment stands, and changes nothing there. A paid
     * payment that was not verified yet is still pending: only verify() makes
     * the money certain.
     *
     * @throws PaymentException
     */
    public function status(Payment $payment): Payment
    {
        $payment = clone $payment;
        $this->runner->run(Operation::Status, ChecksStatus::class, $payment, null, static fn (ChecksStatus $gateway) => $gateway->status($payment));

        return $payment;
    }

    /**
     * Asks the gateway where a refund stands. After Code::RefundNotFound the
     * refund never arrived, and it is safe to send it again.
     *
     * @throws PaymentException
     */
    public function refundStatus(Payment $payment, Refund $refund): Refund
    {
        $refund = clone $refund;
        $this->runner->run(Operation::RefundStatus, Refunds::class, clone $payment, $refund, static fn (Refunds $gateway) => $gateway->refundStatus($payment, $refund));

        return $refund;
    }

    /** A payment from the package's own table, which the config's store turns on. */
    public function find(string $id): ?Payment
    {
        return $this->store()->find($id);
    }

    /** @return Collection<int, \stdClass> what happened to a payment, oldest first; it needs store like find() */
    public function history(string $id): Collection
    {
        return $this->store()->history($id);
    }

    private function store(): Store
    {
        return $this->store ?? throw new LogicException('pardakht: set PARDAKHT_STORE=true in .env, and run the migrations.');
    }

    private function forget(Payment $payment): void
    {
        $this->client->quietly('not forgotten', fn (): bool => $this->cache->forget(self::verifiedKey($payment)));
    }

    private static function verifiedKey(Payment $payment): string
    {
        return Client::key('verified', $payment->gateway, $payment->token);
    }
}
