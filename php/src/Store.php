<?php

namespace Negahi\Pardakht;

use Closure;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Collection;
use Throwable;

/**
 * Keeps payments and their events in two tables, when the config says so.
 *
 * @internal
 */
final class Store
{
    public function __construct(private readonly ConnectionInterface $db) {}

    /**
     * Keeps the payment and the event, each by itself, so that one that can't be
     * stored doesn't take the other with it.
     */
    public function add(OperationFinished $event): void
    {
        [$payment, $refund, $error, $failed] = [$event->payment, $event->refund, $event->error, null];
        $asked = $event->operation === Operation::Status && $error !== null; // the payment is as the application had it
        if ($refund === null && ! $asked) { // a refund doesn't change its payment
            try {
                $this->apart(fn () => $this->addPayment($event));
            } catch (Throwable $failed) {
                // It is thrown after the event is stored.
            }
        }
        $this->apart(fn (): bool => $this->db->table('pardakht_events')->insert([
            'payment_id' => $payment->id,
            'gateway' => $payment->gateway,
            'operation' => $event->operation->value,
            'status' => ($refund ?? $payment)->status->value,
            'refund_id' => $refund->id ?? '',
            'amount' => ($refund ?? $payment)->amount->rials,
            'error_code' => $error?->reason->value ?? '',
            'bank_code' => self::short($error->bankCode ?? ''),
            'bank_message' => Mask::text($error->bankMessage ?? ''),
            'tracking_code' => self::short(($refund ?? $payment)->trackingCode),
            'duration_ms' => $event->durationMs,
            'created_at' => now(),
        ]));
        if ($failed !== null) {
            throw $failed;
        }
    }

    /**
     * Writes a payment over the one that is there, unless that one is further.
     * Operations of one payment can end in another order than they began.
     */
    private function addPayment(OperationFinished $event): void
    {
        [$payment, $now, $starts] = [$event->payment, now(), $event->operation === Operation::Start];
        $values = [
            'gateway' => $payment->gateway,
            'status' => $payment->status->value,
            'amount' => $payment->amount->rials,
            'data' => json_encode($payment, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE),
            'updated_at' => $now,
        ];
        // A start that failed has no token, and the payment that is there may have one.
        $update = fn (): bool => ! ($starts && $event->error !== null)
            && $this->db->table('pardakht_payments')->where('payment_id', $payment->id)->whereNotIn('status', self::further($event))->update($values) > 0;
        $insert = fn (): bool => $this->db->table('pardakht_payments')->insertOrIgnore($values + ['payment_id' => $payment->id, 'created_at' => $now]) > 0;

        // The last update is for a row that came in between.
        (! $starts && $update()) || $insert() || $update();
    }

    /** @return list<string> the statuses that the event's payment doesn't replace */
    private static function further(OperationFinished $event): array
    {
        [$status, $operation] = [$event->payment->status, $event->operation];
        $further = match (true) {
            $status === Status::Reversed => [],
            $status === Status::Paid,
            $status === Status::Unknown && $operation === Operation::Reverse,
            in_array($status, [Status::Failed, Status::Canceled], true) && $operation === Operation::Status => [Status::Reversed],
            $status === Status::Verified => [Status::Reversed, Status::Paid],
            default => [Status::Reversed, Status::Paid, Status::Verified],
        };

        return array_column($further, 'value');
    }

    /**
     * Runs a query so that its failure doesn't end the transaction that the
     * application may have open, which PostgreSQL would otherwise do.
     *
     * @template T
     *
     * @param  Closure(): T  $query
     * @return T
     */
    private function apart(Closure $query): mixed
    {
        return $this->db->transactionLevel() > 0 ? $this->db->transaction($query) : $query();
    }

    /** Cuts what its column has no place for. */
    private static function short(string $text): string
    {
        return mb_strlen($text) > 255 ? mb_substr($text, 0, 254).'…' : $text;
    }

    /**
     * A refund that the events tell of. One that failed counts only when the
     * gateway said so later: another one can fail before it is sent.
     *
     * @return array{sent: array<string, mixed>, answered: bool}|null
     */
    public function refund(Payment $payment, Refund $refund): ?array
    {
        $events = $this->apart(fn (): Collection => $this->db->table('pardakht_events')->where('payment_id', $payment->id)->where('refund_id', $refund->id)->orderByDesc('id')->get());
        foreach ($events as $event) {
            if (in_array($event->status, ['refund_pending', 'refunded', 'unknown'], true)) {
                return [
                    'sent' => ['id' => $refund->id, 'amount' => (int) $event->amount, 'status' => $event->status, 'tracking_code' => $event->tracking_code],
                    'answered' => $event->status !== 'unknown',
                ];
            }
            if ($event->status === 'failed' && $event->operation === 'refund_status' && in_array($event->error_code, ['', 'refund_not_found'], true)) {
                return null;
            }
        }

        return null;
    }

    public function find(string $id): ?Payment
    {
        $data = $this->db->table('pardakht_payments')->where('payment_id', $id)->value('data');

        return is_string($data) ? Payment::fromArray(json_decode($data, true, 512, JSON_THROW_ON_ERROR)) : null;
    }

    /** @return Collection<int, \stdClass> */
    public function history(string $id): Collection
    {
        return $this->db->table('pardakht_events')->where('payment_id', $id)->orderBy('id')->get();
    }
}
