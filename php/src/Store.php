<?php

namespace Negahi\Pardakht;

use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Collection;

/**
 * Keeps payments and their events in two tables, when the config says so.
 *
 * @internal
 */
final class Store
{
    public function __construct(private readonly ConnectionInterface $db) {}

    public function add(OperationFinished $event): void
    {
        [$payment, $refund, $error, $now] = [$event->payment, $event->refund, $event->error, now()];
        if ($refund === null) { // a refund doesn't change its payment
            $this->db->table('pardakht_payments')->upsert([[
                'payment_id' => $payment->id,
                'gateway' => $payment->gateway,
                'status' => $payment->status->value,
                'amount' => $payment->amount->rials,
                'data' => json_encode($payment, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE),
                'created_at' => $now,
                'updated_at' => $now,
            ]], ['payment_id'], ['gateway', 'status', 'amount', 'data', 'updated_at']);
        }
        $this->db->table('pardakht_events')->insert([
            'payment_id' => $payment->id,
            'gateway' => $payment->gateway,
            'operation' => $event->operation->value,
            'status' => ($refund ?? $payment)->status->value,
            'refund_id' => $refund->id ?? '',
            'amount' => ($refund ?? $payment)->amount->rials,
            'error_code' => $error?->reason->value ?? '',
            'bank_code' => $error->bankCode ?? '',
            'bank_message' => Mask::text($error->bankMessage ?? ''),
            'tracking_code' => ($refund ?? $payment)->trackingCode,
            'duration_ms' => $event->durationMs,
            'created_at' => $now,
        ]);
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
