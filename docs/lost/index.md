# Handle a lost answer from a gateway

Verify a payment again from a job when the gateway's answer didn't arrive.

If verify gets no answer, the money may have moved. The status is then `unknown` and not `failed`. Run a job every few minutes that verifies the `pending` and `unknown` payments again:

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

You may repeat this safely. Where a second verify is an error at the gateway, the package asks for the status first. Stop after about an hour, and let a person check the payments that are still `unknown`. If the package stores the payments, [its table can find them](../stored/#open). A payment whose customer never came back gives `in_progress` until its time ends.

Some gateways can't verify a payment without the callback, because only the callback has the number that they need: Saman, Mellat, IranKish, Sepehr, PayPing, PayStar, BitPay, ParsPal, Sepordeh, Digipay, and Etebarino. For these gateways, save the payment that a failed verify returns, as in [Verifying the payment](../pay/#callback). The job can then finish it. At IranKish, the status also returns this number.

