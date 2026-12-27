# واریز به شبا با وندار و جیبیت

پول را فقط یک بار به یک شبا بفرستید، دنبالش کنید، و بدانید اگر پاسخ گم شد چه کنید.

واریز پول را از حساب شما نزد وندار یا جیبیت به هر شبایی می‌فرستد، مثلاً به یک فروشنده.

## روشن کردن


```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_PAYOUT_API_KEY=...
JIBIT_PAYOUT_SECRET_KEY=...
JIBIT_PAYOUT_IBAN=IR...
```


قبل از استفاده، بخش [refresh token وندار](../gateways/#facilitators) را بخوانید. جیبیت برای مبلغ‌های بزرگ‌تر ممکن است آی‌پی سرورتان را بخواهد. بدون `JIBIT_PAYOUT_IBAN`، موجودی خطای `unsupported` می‌دهد.

## فرستادن پول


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
// Save $payout->toArray(). Payout::fromArray() reads it.
```


در وندار `reason` اجباری و یکی از کدهای بانک مرکزی است، مثل `GDDS`، و مبلغ باید تومان کامل باشد. در جیبیت یکی از نام‌های خود جیبیت است و می‌تواند خالی باشد.

## پول کجاست

بانک‌ها پول را در چند نوبت در روز جابه‌جا می‌کنند، پس واریز مدتی `pending` می‌ماند. وضعیتش را از یک job بپرسید:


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
| `pending` | در راه است |
| `paid` | رسید. بانک هنوز ممکن است آن را پس بفرستد، مثلاً از یک حساب بسته، و آن‌وقت `failed` می‌شود |
| `canceled` | خودتان آن را پس گرفتید |
| `failed` | فرستاده نشد، یا برگشت |
| `unknown` | پاسخ گم شد، یا فقط بخشی از آن رسید |

## وقتی پاسخ گم شود

بعد از `unknown` هیچ‌وقت اول پول را دوباره نفرستید. چند دقیقه صبر کنید و وضعیت را بپرسید. اگر `failed` یا `canceled` بود، یک واریز با شناسه‌ی جدید بفرستید. اگر `unknown` ماند، یک نفر باید پنل شرکت را ببیند.

واریزی که `tracking_code` دارد یا `pending` نیست هیچ‌وقت دو بار فرستاده نمی‌شود و خطای `invalid_state` می‌دهد. واریزها در جدول‌های پکیج نیستند، پس خودتان ذخیره‌شان کنید. هر عملیات واریز رویداد خودش را دارد: در Go `PayoutEvent`، و در Rust و PHP `PayoutFinished`.

