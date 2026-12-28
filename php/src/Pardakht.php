<?php

namespace Negahi\Pardakht;

use Illuminate\Contracts\Cache\Repository as Cache;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response as Page;
use Illuminate\Support\Collection;
use LogicException;
use Negahi\Pardakht\Contracts\CancelsPayouts;
use Negahi\Pardakht\Contracts\ChecksEligibility;
use Negahi\Pardakht\Contracts\ChecksStatus;
use Negahi\Pardakht\Contracts\Delivers;
use Negahi\Pardakht\Contracts\Gateway;
use Negahi\Pardakht\Contracts\HasPhotos;
use Negahi\Pardakht\Contracts\Inquires;
use Negahi\Pardakht\Contracts\InquiresRegistry;
use Negahi\Pardakht\Contracts\PaysOut;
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
    ) {}

    /**
     * Registers a payment at the order's gateway. Save the payment before you
     * send the customer to it with redirect().
     *
     * An order without a gateway goes to the first one that takes its amount: the
     * config's default, or the first of your accounts by priority. When it fails
     * and the order has a fallback, those gateways are tried. The payment tells
     * which one took it, and the exception is the last gateway's.
     *
     * @throws PaymentException
     */
    public function start(Order $order): Payment
    {
        $gateways = $this->gateways->now();
        $names = [$order->gateway ?? '', ...$order->fallback];
        $last = array_key_last($names);
        foreach ($names as $i => $name) {
            $payment = new Payment($order->id, $name, $order->amount);
            try {
                $this->runner->run(Operation::Start, Gateway::class, $payment, null, static function (Gateway $gateway, Info $info) use ($order, $payment): void {
                    $order->check();
                    if ($info->kind === Kind::Services) {
                        throw new PaymentException(Code::Unsupported, '', 'the gateway has no settings for payments');
                    }
                    if (! $info->takes($order->amount)) {
                        throw new PaymentException(Code::AmountOutOfRange);
                    }
                    $gateway->start($order, $payment);
                    if ($payment->token === '' || $payment->redirectUrl === '') {
                        throw new PaymentException(Code::UnknownError, '', "the gateway's answer has no payment");
                    }
                    $payment->payer = $order->payer->kept($info);
                }, $gateways);

                return $payment;
            } catch (PaymentException $e) {
                if ($i === $last) {
                    throw $e;
                }
            }
        }

        throw new LogicException; // the last gateway returned or threw
    }

    /**
     * Sends the customer to the gateway, for an application whose pages come from
     * the server. A front end of your own can do it with $redirectUrl and
     * $redirectFields of the payment instead: it opens the URL, or posts the
     * fields there in a form when there are any.
     */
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
     * For an order with a payer, look at payerMatched too. No is a paid payment
     * whose money came from someone else, so give it back with reverse() or
     * refund().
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
        $this->runner->run(Operation::Verify, Gateway::class, $payment, null, function (Gateway $gateway, Info $info) use ($payment, $fields): void {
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
            $payment->cardHash = preg_match('/^[0-9a-f]{64}$/iD', $payment->cardHash) === 1 ? strtoupper($payment->cardHash) : '';
            $payment->payerMatched = Payer::matched($payment, $info);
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
     * gateways: it stays RefundPending until refundStatus() says otherwise.
     *
     * A refund is sent only once, and its id says which one it is: a repeat gets
     * the answer of the first. When that answer was lost, it is Unknown, and the
     * refund goes again only after refundStatus() said Failed. The package compares
     * each refund with the payment's amount, but not the sum of several, so the
     * application keeps that sum. Save the refund before you send it, too.
     *
     * @throws PaymentException
     */
    public function refund(Payment $payment, Refund $refund): Refund
    {
        [$payment, $refund] = [clone $payment, clone $refund];
        if (in_array($refund->status, [Status::RefundPending, Status::Refunded], true)) {
            return $refund;
        }
        $this->runner->run(Operation::Refund, Refunds::class, $payment, $refund, function (Refunds $gateway) use ($payment, $refund): void {
            if ($refund->id === '' || $refund->amount->rials <= 0) {
                throw new PaymentException(Code::InvalidRequest, '', 'the refund needs an id and an amount');
            }
            if ($refund->amount->rials > $payment->amount->rials) {
                throw new PaymentException(Code::RefundExceedsPayment);
            }
            $this->runner->once(
                self::refundKey($payment, $refund),
                $payment,
                $refund,
                static fn (Refund|Payout $sent): bool => $sent->amount->equals($refund->amount),
                static fn () => $gateway->refund($payment, $refund),
            );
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

    /** @return list<Info> the active accounts by priority, or the gateways that the config has settings for */
    public function gateways(): array
    {
        return array_column($this->gateways->now()->active(), 1);
    }

    /**
     * The gateways that take the amount, for a checkout page. It asks the
     * services that decide by themselves, and leaves out those that refuse or
     * don't answer in 5 seconds. Of several accounts at one gateway, only the first
     * that takes the amount is here.
     *
     * @return list<Info>
     */
    public function available(Money $amount): array
    {
        $timeout = $this->client->timeout;
        $this->client->timeout = min(5, $timeout);
        [$available, $drivers] = [[], []];
        $gateways = $this->gateways->now();
        foreach ($gateways->active() as $name => [$gateway, $info]) {
            $driver = $gateways->driver($name);
            if (! $info->takes($amount) || isset($drivers[$driver])) {
                continue;
            }
            if ($gateway instanceof ChecksEligibility) {
                $note = new Eligibility(false);
                try {
                    $this->runner->run(Operation::Eligible, ChecksEligibility::class, new Payment('', $name, $amount), null, static function (ChecksEligibility $gateway) use (&$note, $amount): void {
                        $note = $gateway->eligible($amount);
                    }, $gateways);
                } catch (PaymentException) {
                    // It is in the log, and the service is left out.
                }
                if (! $note->eligible) {
                    continue;
                }
                $info = $info->with($note);
            }
            $available[] = $info;
            if ($driver !== '') {
                $drivers[$driver] = true;
            }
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
        [$payment, $refund] = [clone $payment, clone $refund];
        $this->runner->run(Operation::RefundStatus, Refunds::class, $payment, $refund, function (Refunds $gateway) use ($payment, $refund): void {
            $key = self::refundKey($payment, $refund);
            try {
                $gateway->refundStatus($payment, $refund);
            } catch (PaymentException $e) {
                if ($e->reason === Code::RefundNotFound) {
                    $this->runner->unremember($key); // it may go again
                }

                throw $e;
            }
            $refund->status === Status::Failed ? $this->runner->unremember($key) : $this->runner->remember($key, $refund, true);
        });

        return $refund;
    }

    /**
     * Finds the account of a card or an IBAN, and whose it is. The company takes a
     * fee for each inquiry, also when it finds nothing.
     *
     * @throws PaymentException
     */
    public function accountOf(string $gateway, string $cardOrIban): Account
    {
        $cardOrIban = self::compact($cardOrIban);

        return $this->runner->inquire(Operation::Account, Inquires::class, $gateway, preg_match('/^(IR\d{24}|\d{16})$/D', $cardOrIban) === 1, static fn (Inquires $gateway): Account => $gateway->accountOf($cardOrIban));
    }

    /**
     * Asks whether what a person has belongs to one person: a national code and
     * the owner of a mobile number, a card, or an IBAN, or a name. A company has a
     * national ID in the place of the code. A gateway has only some of these
     * pairs, and the others are Code::Unsupported.
     *
     * @throws PaymentException
     */
    public function match(string $gateway, Person $person): Matching
    {
        $person = new Person($person->nationalCode, $person->mobile, self::compact($person->card), self::compact($person->iban), self::compact($person->birthDate), $person->firstName, $person->lastName, $person->companyId);
        $valid = preg_match('/^(\d{10})?$/D', $person->nationalCode) === 1
            && preg_match('/^(\d{16})?$/D', $person->card) === 1
            && preg_match('/^(IR\d{24})?$/D', $person->iban) === 1
            && preg_match('/^(1[34]\d{6})?$/D', $person->birthDate) === 1
            && preg_match('/^(\d{11})?$/D', $person->companyId) === 1;

        return $this->runner->inquire(Operation::Match, Inquires::class, $gateway, $valid, static fn (Inquires $gateway): Matching => $gateway->match($person));
    }

    /**
     * Finds who has a national code and a birth date, which is in the Iranian
     * calendar: 1370-01-31.
     *
     * @throws PaymentException
     */
    public function identityOf(string $gateway, string $nationalCode, string $birthDate): Identity
    {
        $birthDate = self::compact($birthDate);
        $valid = preg_match('/^\d{10}$/D', $nationalCode) === 1 && preg_match('/^1[34]\d{6}$/D', $birthDate) === 1;

        return $this->runner->inquire(Operation::Identity, Inquires::class, $gateway, $valid, static fn (Inquires $gateway): Identity => $gateway->identityOf($nationalCode, $birthDate));
    }

    /**
     * Finds the address of a postal code.
     *
     * @throws PaymentException
     */
    public function addressOf(string $gateway, string $postalCode): Address
    {
        $postalCode = self::compact($postalCode);

        return $this->runner->inquire(Operation::Address, Inquires::class, $gateway, preg_match('/^\d{10}$/D', $postalCode) === 1, static fn (Inquires $gateway): Address => $gateway->addressOf($postalCode));
    }

    /**
     * Finds the photos of who has a national code and a birth date. It is
     * Code::NotFound when the registry has none.
     *
     * @throws PaymentException
     */
    public function photosOf(string $gateway, string $nationalCode, string $birthDate): Photos
    {
        $birthDate = self::compact($birthDate);
        $valid = preg_match('/^\d{10}$/D', $nationalCode) === 1 && preg_match('/^1[34]\d{6}$/D', $birthDate) === 1;

        return $this->runner->inquire(Operation::Photos, HasPhotos::class, $gateway, $valid, static fn (HasPhotos $gateway): Photos => $gateway->photosOf($nationalCode, $birthDate));
    }

    /**
     * Finds who has a FIDA code, the number of foreigners in Iran.
     *
     * @throws PaymentException
     */
    public function foreignerOf(string $gateway, string $fida): Foreigner
    {
        $fida = self::compact($fida);

        return $this->runner->inquire(Operation::Foreigner, InquiresRegistry::class, $gateway, preg_match('/^\d{6,16}$/D', $fida) === 1, static fn (InquiresRegistry $gateway): Foreigner => $gateway->foreignerOf($fida));
    }

    /**
     * Finds the company of a national ID, which has 11 digits.
     *
     * @throws PaymentException
     */
    public function companyOf(string $gateway, string $nationalId): Company
    {
        return $this->runner->inquire(Operation::Company, InquiresRegistry::class, $gateway, preg_match('/^\d{11}$/D', $nationalId) === 1, static fn (InquiresRegistry $gateway): Company => $gateway->companyOf($nationalId));
    }

    /**
     * Finds who signs for a company, and its board. A member's time can be over,
     * so look at $endDate.
     *
     * @throws PaymentException
     */
    public function signersOf(string $gateway, string $nationalId): Signers
    {
        return $this->runner->inquire(Operation::Signers, InquiresRegistry::class, $gateway, preg_match('/^\d{11}$/D', $nationalId) === 1, static fn (InquiresRegistry $gateway): Signers => $gateway->signersOf($nationalId));
    }

    /**
     * The money that payouts can use.
     *
     * @throws PaymentException
     */
    public function balanceOf(string $gateway): Money
    {
        return $this->runner->inquire(Operation::Balance, PaysOut::class, $gateway, true, static fn (PaysOut $gateway): Money => $gateway->balance());
    }

    /**
     * Sends money to an IBAN. Banks move it in cycles, so it stays Pending until
     * payoutStatus() says otherwise.
     *
     * A payout is sent only once. When its answer was lost it is Unknown: ask
     * payoutStatus(), and send a payout with a new id only after that one says
     * Failed or Canceled. A repeat with the same id gets the answer of the first.
     *
     * @throws PaymentException
     */
    public function sendPayout(Payout $payout): Payout
    {
        $payout = clone $payout;
        $payout->iban = self::compact($payout->iban);
        $this->runner->payout(Operation::Payout, PaysOut::class, $payout, function (PaysOut $gateway) use ($payout): void {
            if ($payout->status !== Status::Pending || $payout->trackingCode !== '') {
                throw new PaymentException(Code::InvalidState, '', 'the payout was sent before', $payout->status);
            }
            if ($payout->id === '' || $payout->amount->rials <= 0 || preg_match('/^IR\d{24}$/D', $payout->iban) !== 1) {
                throw new PaymentException(Code::InvalidRequest, '', 'the payout needs an id, an amount, and an IBAN');
            }
            $this->runner->locked(Client::key('lock payout', $payout->gateway, $payout->id), fn () => $this->runner->once(
                Client::key('payout', $payout->gateway, $payout->id),
                null,
                $payout,
                static fn (Refund|Payout $sent): bool => $sent instanceof Payout && $sent->amount->equals($payout->amount) && $sent->iban === $payout->iban,
                static fn () => $gateway->sendPayout($payout),
            ));
        });

        return $payout;
    }

    /**
     * Asks where a payout stands. A bank can also send a paid one back, for example
     * when the account is closed, and then it is Failed.
     *
     * @throws PaymentException
     */
    public function payoutStatus(Payout $payout): Payout
    {
        $payout = clone $payout;
        $this->runner->payout(Operation::PayoutStatus, PaysOut::class, $payout, static fn (PaysOut $gateway) => $gateway->payoutStatus($payout));

        return $payout;
    }

    /**
     * Takes back a payout that the bank didn't start yet.
     *
     * @throws PaymentException
     */
    public function cancelPayout(Payout $payout): Payout
    {
        $payout = clone $payout;
        $this->runner->payout(Operation::CancelPayout, CancelsPayouts::class, $payout, static fn (CancelsPayouts $gateway) => $gateway->cancelPayout($payout));

        return $payout;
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

    /** A card, an IBAN, or a date without what people write between the digits. */
    private static function compact(string $number): string
    {
        return strtoupper(str_replace([' ', '-', '/'], '', $number));
    }

    private function store(): Store
    {
        return $this->store ?? throw new LogicException('pardakht: set PARDAKHT_STORE=true in .env, and publish and run the migrations.');
    }

    private function forget(Payment $payment): void
    {
        $this->client->quietly('not forgotten', fn (): bool => $this->cache->forget(self::verifiedKey($payment)));
    }

    private static function refundKey(Payment $payment, Refund $refund): string
    {
        return Client::key('refund', $payment->gateway, $payment->token, $payment->id, $refund->id);
    }

    private static function verifiedKey(Payment $payment): string
    {
        return Client::key('verified', $payment->gateway, $payment->token);
    }
}
