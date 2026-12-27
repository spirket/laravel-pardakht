# Events for payments and refunds

Listen for each payment that was started, paid, or refunded, and for each failure.

Each operation ends with one event, well or not. It has the operation, the payment, the refund, the error, and how long it took:

```go
func RecordPayment(ctx context.Context, e pardakht.Event) error {
	if e.Operation == pardakht.OpVerify && e.Err == nil {
		// e.Payment is paid.
	}

	return nil
}

laravel.Listen(RecordPayment)
```

```rust
use laravel::event::{Event, listener};
use laravel_pardakht::{Operation, OperationFinished};

#[listener]
pub async fn record_payment(event: Event<OperationFinished>) {
    if event.operation == Operation::Verify && event.error.is_none() {
        // event.payment is paid.
    }
}
```

```php
Event::listen(function (OperationFinished $event) {
    if ($event->operation === Operation::Verify && $event->error === null) {
        // $event->payment is paid.
    }
});
```

A listener that fails is in the log and doesn't fail the payment.

