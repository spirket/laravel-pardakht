# رویدادهای پرداخت و برگشت پول

به هر پرداختی که شروع، پرداخت یا برگشت داده شده و به هر خطا گوش کنید.

هر عملیات، موفق یا ناموفق، با یک رویداد تمام می‌شود. رویداد نوع عملیات، پرداخت، برگشت پول، خطا و مدت آن را دارد:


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


اگر listener خطا بدهد، خطا در لاگ می‌آید و پرداخت خراب نمی‌شود.

