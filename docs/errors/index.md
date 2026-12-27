# Handle payment errors in Laravel

The type of every error, the 33 codes of the package, and the gateway's own code beside them.

Every action gives the same type of error, with a code of the package and the gateway's own code:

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
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\PaymentException;

try {
    $payment = Pardakht::verify($payment, $request);
} catch (PaymentException $e) {
    $e->reason;      // Code::InvalidIp
    $e->status;      // where the payment stands now; $e->payment has all of it
    $e->bankCode;    // "-62", the gateway's own code
    $e->bankMessage; // the gateway's own words
}
```

## Error codes

| Codes | Cause |
| --- | --- |
| `invalid_ip`, `invalid_merchant`, `invalid_merchant_or_ip`, `invalid_credentials`, `merchant_inactive`, `not_allowed`, `invalid_callback_url` | **Your account or settings.** A person must fix them |
| `invalid_request`, `amount_out_of_range`, `duplicate_order`, `too_many_requests`, `unsupported` | **The request.** No money was taken |
| `canceled`, `not_paid`, `payer_mismatch`, `customer_not_eligible` | **The customer.** They didn't pay, paid with a card that isn't the [payer's](../payer/index.md), or the credit service refused them |
| `payment_not_found`, `callback_mismatch`, `amount_mismatch`, `verify_expired`, `invalid_state`, `in_progress` | **The payment.** It isn't in a state that allows this action. After `verify_expired` the money goes back to the customer |
| `refund_not_allowed`, `refund_expired`, `refund_exceeds_payment`, `refund_not_found`, `refund_failed` | **The refund.** The gateway refused it or can't find it |
| `not_found`, `insufficient_balance` | **An inquiry or a payout.** The provider has no record of this number, or your account there is short of money |
| `gateway_error`, `gateway_unreachable`, `unknown_result`, `unknown_error` | **The gateway.** After `gateway_unreachable` nothing has changed. After the others, the payment may have changed |

If the package doesn't know a code, you get `unknown_error` with the gateway's own code and message.

