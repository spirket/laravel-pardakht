# Refund, reverse, and settle a payment

Reverse, refund, settle, deliver, and update, where the gateway has them.

Give each refund your own id, and save it like a payment:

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

A refund usually stays `refund_pending` for some time. When its answer is lost, ask for its status first. After `refund_not_found` it never arrived, and it is safe to send it again.

The other actions, for the [gateways that have them](../gateways/index.md):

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
| Reverse | Undoes a whole payment before the bank settles it |
| Deliver | Tells the credit service that the customer has the goods |
| Update | Lowers a credit payment to the items that are left after a return |
| Status | Asks where a payment stands and changes nothing. A payment that isn't verified yet is `pending` here, even when the customer paid |

