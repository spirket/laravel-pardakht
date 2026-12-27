# Install Laravel Pardakht in PHP, Go, or Rust

Add the package to an application in Laravel for PHP, Laravel Go, or Laravel Rust, and register its gateways.

Install the package in your application:

```sh
go get github.com/spirket/laravel-pardakht
```

```sh
cargo add laravel-pardakht
```

```sh
composer require spirket/laravel-pardakht
```

In Go and Rust, register the package with the gateways that your application uses. In PHP, Laravel discovers the package, and a gateway is active when its settings are in `.env`:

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

Then add the settings of each gateway to `.env`. The variables of every gateway are in [Gateways](../gateways/index.md):

```ini
ZARINPAL_MERCHANT_ID=your-merchant-id
ZARINPAL_SANDBOX=true

TOROBPAY_CLIENT_ID=...
TOROBPAY_CLIENT_SECRET=...
TOROBPAY_USERNAME=...
TOROBPAY_PASSWORD=...
```

If a gateway that you registered misses a setting, the application doesn't start in Go and Rust. In PHP, a gateway without settings is off, and a gateway with only some of its settings gives an error.

