# وقتی پاسخ درگاه گم می‌شود

وقتی تأیید پاسخی ندارد وضعیت unknown است و یک job دوباره تأیید می‌کند.

اگر تأیید پاسخی نداشته باشد، شاید پول جابه‌جا شده باشد. پس وضعیت `unknown` است، نه `failed`. یک job بگذارید که هر چند دقیقه پرداخت‌های `pending` و `unknown` را دوباره تأیید کند:


```go
// Every few minutes, for the payments that are pending or unknown:
payment, err := pardakht.Verify(ctx, order.Payment.V, nil)
```

```rust
// Every few minutes, for the payments that are pending or unknown:
let result = verify(&payment, None).await;
```

```php
// Every few minutes, for the payments that are pending or unknown:
$payment = Pardakht::verify($order->payment, null);
```


تکرارش بی‌خطر است. هر جا که تأیید دوم در درگاه خطا باشد، پکیج اول وضعیت را می‌پرسد. بعد از حدود یک ساعت تکرار را تمام کنید و هر چه هنوز `unknown` است را یک نفر بررسی کند. پرداختی که مشتری‌اش برنگشته، تا پایان مهلتش `in_progress` می‌ماند.

سامان، ملت، ایران‌کیش، سپهر، پی‌پینگ، پی‌استار، بیت‌پی، پارس‌پال، سپرده، دیجی‌پی و اعتبارینو بدون callback تأیید نمی‌شوند، چون شماره‌ای که لازم دارند فقط در callback است. پرداختی را که تأییدِ ناموفق برمی‌گرداند مثل نمونه‌ی بالا ذخیره کنید تا job بتواند کار را تمام کند. در ایران‌کیش، پرسیدن وضعیت هم آن شماره را می‌آورد.

