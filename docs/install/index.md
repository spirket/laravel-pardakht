# Install Laravel Pardakht in PHP, Go, or Rust

Add the package to an application in Laravel Go, Laravel Rust, or Laravel for PHP, and list its gateways.

| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-pardakht` |
| **Rust** | `cargo add laravel-pardakht` |
| **PHP** | `composer require spirket/laravel-pardakht` |

In Go and Rust, list the gateways that the application uses:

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

In PHP there is nothing to list: a gateway is active when its settings are in `.env`.

```ini
ZARINPAL_MERCHANT_ID=your-merchant-id
ZARINPAL_SANDBOX=true

TOROBPAY_CLIENT_ID=...
TOROBPAY_CLIENT_SECRET=...
TOROBPAY_USERNAME=...
TOROBPAY_PASSWORD=...
```

In Go and Rust the application doesn't start when a listed gateway misses a setting. In PHP, a gateway without any of its settings is off, and one with only some of them is an error.

