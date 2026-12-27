# Events for payments and refunds

Listen for payments that were started, paid, or refunded, and for failures.

Each operation dispatches one event when it finishes, whether it succeeds or fails. The event has the operation, the payment, the refund, the error, and the duration:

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

If a listener fails, its error is in the log, and the payment isn't affected.

