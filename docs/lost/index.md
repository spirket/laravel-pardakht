# When the gateway's answer is lost

When a verify has no answer the status is unknown, and a job verifies again.

When a verify has no answer, the money may have moved. The status is then `unknown`, not `failed`. Run a job every few minutes that verifies again the payments that are `pending` or `unknown`:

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

It is safe to repeat. Where a second verify is an error at the gateway, the package asks for the status first. Stop after an hour or so, and let a person look at what is still `unknown`. A payment whose customer never came back is `in_progress` until its time ends.

Without a callback, Saman, Mellat, IranKish, Sepehr, PayPing, PayStar, BitPay, ParsPal, Sepordeh, Digipay, and Etebarino can't verify, because only the callback has the number that they need. Save the payment that a failed verify returns, as in the example above, and the job can finish it. At IranKish, asking for the status brings that number too.

