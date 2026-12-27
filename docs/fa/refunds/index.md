# استرداد، لغو و تسویه‌ی پرداخت

پول را برگردانید، پرداخت را لغو یا تسویه کنید و تحویل یا مرجوعی را به سرویس اعتباری اعلام کنید.

## استرداد یک پرداخت

به هر استرداد یک شناسه از خودتان بدهید و آن را مانند پرداخت ذخیره کنید:


```go
refund, err := pardakht.RefundPayment(ctx, payment, pardakht.Refund{ID: "r-1001", Amount: pardakht.Toman(50_000)})
// استرداد را ذخیره کنید. بعداً، اگر StatusRefundPending یا StatusUnknown بود:
refund, err = pardakht.RefundStatus(ctx, payment, refund)
```

```rust
let refund = laravel_pardakht::refund(
    &payment,
    Refund { id: "r-1001".into(), amount: Money::toman(50_000), ..Default::default() },
)
.await?;
// استرداد را ذخیره کنید. بعداً، اگر RefundPending یا Unknown بود:
let refund = laravel_pardakht::refund_status(&payment, refund).await?;
```

```php
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Refund;

$refund = Pardakht::refund($payment, new Refund('r-1001', Money::toman(50_000)));
// مقدار $refund->toArray() را ذخیره کنید. بعداً، اگر RefundPending یا Unknown بود:
$refund = Pardakht::refundStatus($payment, $refund);
```


استرداد معمولاً مدتی `refund_pending` می‌ماند.

> [!WARNING]
> اگر پاسخ استرداد نرسید، پیش از ارسال دوباره وضعیت آن را بگیرید. فقط `refund_not_found` یعنی درگاه درخواست را دریافت نکرده است و می‌توانید آن را بدون خطر تکرار کنید.

## عملیات دیگر

[درگاه‌هایی که پشتیبانی می‌کنند](../gateways/index.md) این عملیات را هم دارند:


```go
payment, err := pardakht.Reverse(ctx, payment)
err = pardakht.Deliver(ctx, payment, pardakht.Delivery{Invoice: "INV-1", Products: []string{"کفش"}})
payment, err = pardakht.Update(ctx, payment, smallerOrder)
payment, err = pardakht.PaymentStatus(ctx, payment)
```

```rust
let payment = reverse(&payment).await?;
deliver(&payment, Delivery { invoice: "INV-1".into(), at: SystemTime::now(), products: vec!["کفش".into()] }).await?;
let payment = update(&payment, smaller_order).await?;
let payment = status(&payment).await?;
```

```php
$payment = Pardakht::reverse($payment);
Pardakht::deliver($payment, new Delivery('INV-1', ['کفش']));
$payment = Pardakht::update($payment, $smallerOrder);
$payment = Pardakht::status($payment);
```


| عملیات | کاربرد |
| --- | --- |
| لغو (reverse) | کل پرداخت را پیش از تسویه‌ی بانک باطل می‌کند |
| اعلام تحویل (deliver) | به سرویس اعتباری خبر می‌دهد که کالا به مشتری رسیده است |
| کاهش مبلغ (update) | پس از مرجوعی، پرداخت اعتباری را به کالاهای باقی‌مانده محدود می‌کند |
| وضعیت (status) | وضعیت پرداخت را می‌گیرد و چیزی را تغییر نمی‌دهد. پرداختی که تایید نکرده‌اید اینجا `pending` است، حتی اگر مشتری پرداخت کرده باشد |

