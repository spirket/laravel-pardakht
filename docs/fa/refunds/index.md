# برگشت پول، لغو و تسویه‌ی پرداخت

لغو، برگشت پول، تسویه، تحویل و به‌روزرسانی، هر جا که درگاه آن را دارد.

به هر برگشت یک شناسه از خودتان بدهید و آن را مثل پرداخت ذخیره کنید:


```go
refund, err := pardakht.RefundPayment(ctx, payment, pardakht.Refund{ID: "r-1001", Amount: pardakht.Toman(50_000)})
// Save the refund. Later, for one that is StatusRefundPending or StatusUnknown:
refund, err = pardakht.RefundStatus(ctx, payment, refund)
```

```rust
let refund = laravel_pardakht::refund(
    &payment,
    Refund { id: "r-1001".into(), amount: Money::toman(50_000), ..Default::default() },
)
.await?;
// Save the refund. Later, for one that is RefundPending or Unknown:
let refund = laravel_pardakht::refund_status(&payment, refund).await?;
```

```php
$refund = Pardakht::refund($payment, new Refund('r-1001', Money::toman(50_000)));
// Save $refund->toArray(). Later, for one that is RefundPending or Unknown:
$refund = Pardakht::refundStatus($payment, $refund);
```


برگشت پول معمولاً مدتی `refund_pending` می‌ماند. اگر پاسخ آن گم شد، اول وضعیتش را بپرسید. بعد از `refund_not_found` یعنی درخواست اصلاً نرسیده و می‌توانید دوباره بفرستید.

کارهای دیگر، برای [درگاه‌هایی که آن‌ها را دارند](../gateways/index.md):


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


| | |
| --- | --- |
| Reverse | کل پرداخت را قبل از تسویه‌ی بانک لغو می‌کند |
| Deliver | به سرویس اعتباری می‌گوید که کالا به مشتری رسیده است |
| Update | بعد از مرجوعی، پرداخت اعتباری را به کالاهای باقی‌مانده کم می‌کند |
| Status | وضعیت پرداخت را می‌پرسد و چیزی را عوض نمی‌کند. پرداختی که هنوز تأیید نشده اینجا `pending` است، حتی اگر مشتری پول داده باشد |

