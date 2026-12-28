# Payouts to an IBAN with Vandar, Jibit, NextPay, and Aqaye Pardakht

Send money to an IBAN once, follow it, and handle a lost answer safely.

A payout sends money from your account at Vandar, Jibit, or NextPay to any IBAN, for example to a seller. Aqaye Pardakht sends money only to the IBANs that you registered in its panel.

## Configuring payouts

```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_PAYOUT_API_KEY=...
JIBIT_PAYOUT_SECRET_KEY=...
JIBIT_PAYOUT_IBAN=IR...

NEXTPAY_WID=...
NEXTPAY_AUTH=...

AQAYEPARDAKHT_ACCOUNT=...
AQAYEPARDAKHT_CODE=...
```

- **Vandar:** first read about its [refresh token](../gateways/#facilitators).
- **Jibit** may need your server's IP address for larger amounts. Without `JIBIT_PAYOUT_IBAN`, the balance is `unsupported`.
- **Aqaye Pardakht** also needs `AQAYEPARDAKHT_PIN`.

## Sending a payout

```go
payout, err := pardakht.SendPayout(ctx, pardakht.Payout{
	ID:      rand.Text(), // a new one for each payout, also after one that failed
	Gateway: "vandar",
	Amount:  pardakht.Toman(500_000),
	IBAN:    "IR040620000000203505282003",
	Reason:  "GDDS",
})
// Save the payout, also when there is an error.
```

```rust
let result = send_payout(Payout {
    id: Uuid::now_v7().to_string(), // a new one for each payout, also after one that failed
    gateway: "vandar".into(),
    amount: Money::toman(500_000),
    iban: "IR040620000000203505282003".into(),
    reason: "GDDS".into(),
    ..Default::default()
})
.await;
// Save the payout, also when there is an error: it is in error.payout.
```

```php
use Illuminate\Support\Str;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;

try {
    $payout = Pardakht::sendPayout(new Payout(
        id: (string) Str::ulid(), // a new one for each payout, also after one that failed
        gateway: 'vandar',
        amount: Money::toman(500_000),
        iban: 'IR040620000000203505282003',
        reason: 'GDDS',
    ));
} catch (PaymentException $e) {
    $payout = $e->payout;
}
// Save it: a JSON column with the cast Payout::class keeps it.
```

Each provider has its own rules:

- **Vandar** requires a `reason`, which is one of the central bank's codes, such as `GDDS`. The amount must be in whole tomans.
- **Jibit** accepts one of its own names as the `reason`. It may be empty.
- **NextPay** requires the name of the account's owner, as `name` in the payout's `extra`. The ID may have only English letters, digits, `-`, and `_`. The fee is taken from your balance, so the whole amount arrives.
- **Aqaye Pardakht** accepts whole tomans, from 5,000.

## Checking a payout

Banks move the money in cycles, so a payout stays `pending` for some time. Check it from a job:

```go
payout, err = pardakht.PayoutStatus(ctx, payout)
payout, err = pardakht.CancelPayout(ctx, payout) // only at Vandar, before the bank starts
balance, err := pardakht.BalanceOf(ctx, "vandar")
```

```rust
let payout = payout_status(&payout).await?;
let payout = cancel_payout(&payout).await?; // only at Vandar, before the bank starts
let balance = balance_of("vandar").await?;
```

```php
$payout = Pardakht::payoutStatus($payout);
$payout = Pardakht::cancelPayout($payout); // only at Vandar, before the bank starts
$balance = Pardakht::balanceOf('vandar');
```

| Status | Meaning |
| --- | --- |
| `pending` | The money is on its way |
| `paid` | The money arrived. The bank can still send it back, for example from a closed account, and the payout then becomes `failed` |
| `canceled` | You canceled the payout |
| `failed` | The money wasn't sent, or it came back |
| `unknown` | The answer was lost, or only a part of it arrived |

- **NextPay** documents only the status of a payout that arrived. Before that, you get `unknown_result` with its own word in `bank_code`, and the payout keeps its status. If this lasts more than a day or two, check its panel.
- **Aqaye Pardakht** doesn't store your ID, so it can't find a payout whose answer was lost.

## Handling a lost answer

> [!WARNING]
> After `unknown`, don't send the money again. Wait some minutes and check the status first.

If the status is `failed` or `canceled`, send a payout with a new ID. If it stays `unknown`, or if the provider is Aqaye Pardakht, check the provider's panel.

The package never sends the same payout twice. If a payout has a `tracking_code`, or isn't `pending`, you get `invalid_state`. If two requests send the same ID, the second one gets the answer of the first, or `unknown_result` if that was lost. This is remembered for 30 days in the cache, so save the payout with its ID before you send it, and use that ID when a job runs again. The package doesn't store payouts in its tables, so save them yourself. Each operation dispatches an event: `PayoutEvent` in Go, and `PayoutFinished` in Rust and PHP.

