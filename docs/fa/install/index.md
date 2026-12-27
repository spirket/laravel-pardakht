# نصب Laravel Pardakht در PHP، Go یا Rust

پکیج را به برنامه‌ای در Laravel Go، Laravel Rust یا Laravel برای PHP اضافه کنید و درگاه‌هایش را فهرست کنید.


| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-pardakht` |
| **Rust** | `cargo add laravel-pardakht` |
| **PHP** | `composer require spirket/laravel-pardakht` |


در Go و Rust درگاه‌هایی را که برنامه استفاده می‌کند فهرست کنید:


```go
import (
	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/torobpay"
	"github.com/spirket/laravel-pardakht/zarinpal"
)

laravel.Options{
	Packages: []laravel.Package{pardakht.New(zarinpal.New(), torobpay.New())},
}
```

```rust
use laravel::Application;
use laravel_pardakht::PardakhtServiceProvider;
use laravel_pardakht::gateways::{TorobPay, Zarinpal};

Application::configure().with_providers(|providers| {
    providers.add(
        PardakhtServiceProvider::new()
            .gateway(Zarinpal::default())
            .gateway(TorobPay::default()),
    );
})
```


در PHP لازم نیست چیزی فهرست کنید: هر درگاهی که تنظیماتش در `.env` باشد فعال است.


```ini
ZARINPAL_MERCHANT_ID=your-merchant-id
ZARINPAL_SANDBOX=true

TOROBPAY_CLIENT_ID=...
TOROBPAY_CLIENT_SECRET=...
TOROBPAY_USERNAME=...
TOROBPAY_PASSWORD=...
```


در Go و Rust اگر یک درگاه فهرست‌شده تنظیم لازمی را نداشته باشد، برنامه بالا نمی‌آید. در PHP درگاهی که هیچ تنظیمی ندارد خاموش است، و درگاهی که فقط بخشی از تنظیماتش پر شده خطا می‌دهد.

