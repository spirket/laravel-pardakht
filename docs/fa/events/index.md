# ایونت‌های پرداخت و استرداد

به پرداخت‌های شروع‌شده، انجام‌شده و مستردشده و به خطاها گوش دهید.

هر عملیات در پایان یک ایونت دارد، چه موفق باشد و چه ناموفق. ایونت شامل نام عملیات، پرداخت، استرداد، خطا و مدت زمان است:


```go
func RecordPayment(ctx context.Context, e pardakht.Event) error {
	if e.Operation == pardakht.OpVerify && e.Err == nil {
		// پرداخت e.Payment انجام شده است.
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
        // پرداخت event.payment انجام شده است.
    }
}
```

```php
Event::listen(function (OperationFinished $event) {
    if ($event->operation === Operation::Verify && $event->error === null) {
        // پرداخت $event->payment انجام شده است.
    }
});
```


اگر listener خطا بدهد، خطای آن در لاگ می‌آید و پرداخت تغییری نمی‌کند.

