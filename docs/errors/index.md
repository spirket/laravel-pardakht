# Errors of a payment

About 650 codes of the gateways become 33, with the bank's own code and message beside them.

Every action fails in one way:

```go
payment, err := pardakht.Verify(ctx, payment, callback)
if failed, ok := errors.AsType[*pardakht.Error](err); ok {
	failed.Code        // pardakht.InvalidIP
	failed.Status      // where the payment stands now; payment.Status is the same
	failed.BankCode    // "-62", the gateway's own code
	failed.BankMessage // the gateway's own words
}
```

```rust
if let Err(error) = verify(&payment, callback).await {
    error.code; // Code::InvalidIp
    error.status; // where the payment stands now; error.payment has all of it
    error.bank_code; // "-62", the gateway's own code
    error.bank_message; // the gateway's own words
}
```

```php
try {
    $payment = Pardakht::verify($payment, $request);
} catch (PaymentException $e) {
    $e->reason;      // Code::InvalidIp
    $e->status;      // where the payment stands now; $e->payment has all of it
    $e->bankCode;    // "-62", the gateway's own code
    $e->bankMessage; // the gateway's own words
}
```

| Code | |
| --- | --- |
| `invalid_ip`, `invalid_merchant`, `invalid_merchant_or_ip`, `invalid_credentials`, `merchant_inactive`, `not_allowed`, `invalid_callback_url` | **Your account or settings.** Someone has to fix them |
| `invalid_request`, `amount_out_of_range`, `duplicate_order`, `too_many_requests`, `unsupported` | **The request.** Nothing was charged |
| `canceled`, `not_paid`, `payer_mismatch`, `customer_not_eligible` | **The customer** didn't pay, paid with a card that isn't the [payer's](../payer/index.md), or the credit service refused them |
| `payment_not_found`, `callback_mismatch`, `amount_mismatch`, `verify_expired`, `invalid_state`, `in_progress` | **The payment** can't do this, or can't do it now. After `verify_expired` the money goes back to the customer |
| `refund_not_allowed`, `refund_expired`, `refund_exceeds_payment`, `refund_not_found`, `refund_failed` | **The refund** |
| `not_found`, `insufficient_balance` | **An inquiry or a payout.** The company has nothing under this number, or your account there doesn't have the money |
| `gateway_error`, `gateway_unreachable`, `unknown_result`, `unknown_error` | **The gateway.** Nothing changed after `gateway_unreachable`. After the others it may have |

A code that we don't know is `unknown_error`, with the bank's code and message, and never a guess.

