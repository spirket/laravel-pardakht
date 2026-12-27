# نصب Laravel Pardakht در PHP، Go یا Rust

پکیج را به برنامه‌ای در Laravel برای PHP، Laravel Go یا Laravel Rust اضافه کنید و درگاه‌های آن را ثبت کنید.

پکیج را در برنامه‌ی خود نصب کنید:


```sh
go get github.com/spirket/laravel-pardakht
```

```sh
cargo add laravel-pardakht
```

```sh
composer require spirket/laravel-pardakht
```


در Go و Rust، پکیج را همراه درگاه‌هایی که برنامه‌ی شما استفاده می‌کند ثبت کنید. در PHP، لاراول پکیج را خودش پیدا می‌کند و هر درگاهی که تنظیماتش در `.env` باشد فعال است:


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


سپس تنظیمات هر درگاه را به `.env` اضافه کنید. متغیرهای همه‌ی درگاه‌ها در بخش [درگاه‌ها](../gateways/index.md) آمده است:


```ini
ZARINPAL_MERCHANT_ID=your-merchant-id
ZARINPAL_SANDBOX=true

TOROBPAY_CLIENT_ID=...
TOROBPAY_CLIENT_SECRET=...
TOROBPAY_USERNAME=...
TOROBPAY_PASSWORD=...
```


در Go و Rust، اگر تنظیمات درگاهی که ثبت کرده‌اید کامل نباشد، برنامه اجرا نمی‌شود. در PHP، درگاه بدون تنظیمات خاموش است و درگاهی که فقط بخشی از تنظیماتش نوشته شده باشد خطا می‌دهد.

