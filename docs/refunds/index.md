# Refund, reverse, and settle a payment

Return money, reverse a payment, settle it, and tell a credit service about a delivery or a return.

## Refunding a payment

Give each refund an ID of your own, and save it before you send it, as you save a payment:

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
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Refund;

$refund = Pardakht::refund($payment, new Refund('r-1001', Money::toman(50_000)));
// Save $refund->toArray(). Later, for one that is RefundPending or Unknown:
$refund = Pardakht::refundStatus($payment, $refund);
```

A refund usually stays `refund_pending` for some time.

> [!WARNING]
> If the answer of a refund is lost, its status is `unknown`. Don't make a new refund with another ID for it, because the money may go back twice. Ask for the status of the first one.

- **The same ID:** a refund is sent only once. If two requests send the same ID, or a job runs again, the second one gets the answer of the first. If that answer was lost, it gets `unknown_result`, and nothing is sent.
- **Sending again:** the same ID may go again after the gateway surely refused it, or after its status is `failed` or `refund_not_found`. The same ID with another amount is `duplicate_order`.
- **Several refunds of one payment:** the package compares each refund with the amount of the payment, but not the sum of them. Keep the sum yourself, and add up the refunds in a transaction that locks the order.

The package remembers a refund for 30 days in the cache, and also in the [stored events](../stored/index.md), if you turn them on.

## Other actions

The [gateways that support them](../gateways/#features) also have these actions:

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

| Action | What it does |
| --- | --- |
| Reverse | Cancels a whole payment before the bank settles it |
| Deliver | Tells the credit service that the customer has the goods |
| Update | Lowers a credit payment to the items that are left after a return |
| Status | Asks about a payment and changes nothing. A payment that you haven't verified is `pending` here, even if the customer paid |

