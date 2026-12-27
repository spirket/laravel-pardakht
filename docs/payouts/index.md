# Send money to an IBAN with Vandar, Jibit, NextPay, and Aqaye Pardakht

Send money to an IBAN once, follow it, and know what to do when the answer is lost.

A payout sends money from your account at Vandar, Jibit, or NextPay to any IBAN, for example to a seller. Aqaye Pardakht sends it only to the IBANs that you registered in its panel.

## Turn it on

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

Read about [Vandar's refresh token](../gateways/#facilitators) before you use it. Jibit may ask for the IP of your server for larger amounts. Without `JIBIT_PAYOUT_IBAN` the balance is `unsupported`. Aqaye Pardakht needs `AQAYEPARDAKHT_PIN` too.

## Send money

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

Each company wants something of its own:

- **Vandar** requires the `reason`, one of the central bank's codes, such as `GDDS`, and the amount must be whole tomans.
- **Jibit** takes one of its own names as the `reason`, and it can be empty.
- **NextPay** requires the name of the account's owner, as `name` in the payout's `extra`. The id can have only English letters, digits, `-`, and `_`. The fee leaves your balance, so the whole amount arrives.
- **Aqaye Pardakht** takes whole tomans, from 5,000.

## Ask where it is

Banks move the money in cycles, so a payout stays `pending` for a while. Ask from a job:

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

| | |
| --- | --- |
| `pending` | On its way |
| `paid` | It arrived. A bank can still send it back, for example from a closed account, and then it becomes `failed` |
| `canceled` | You took it back |
| `failed` | It didn't leave, or it came back |
| `unknown` | The answer was lost, or only a part arrived |

Two of them tell less:

- **NextPay** explains only the status of a payout that arrived. Until then the status call is the error `unknown_result`, with NextPay's own word in `bank_code`, and the payout keeps the status that it had. Look in NextPay's panel when it stays so for more than a day or two.
- **Aqaye Pardakht** doesn't take your id. When the answer of a payout is lost, nobody can ask for it, and a person must look in its panel before anyone sends it again.

## When the answer is lost

After `unknown`, never send the money again first. Wait some minutes and ask for the status. When that says `failed` or `canceled`, send a payout with a new id. When it stays `unknown`, a person must look in the company's panel.

A payout with a `tracking_code`, or one that isn't `pending`, is never sent twice: it fails with `invalid_state`. Payouts aren't in the package's tables, so save them yourself. Each operation of a payout dispatches its own event: `PayoutEvent` in Go, and `PayoutFinished` in Rust and PHP.

