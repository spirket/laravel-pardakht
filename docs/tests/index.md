# Test payments with a fake gateway

Take payments without a bank during development, and make them fail in a test.

The `fake` gateway takes a payment without a bank. The customer comes back at once and the payment is paid, by the order's payer if it has one. It doesn't work in production.

## Using the fake gateway

```go
import (
	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/fake"
)

pardakht.New(fake.New())
```

```rust
use laravel_pardakht::{PardakhtServiceProvider, gateways::Fake};

PardakhtServiceProvider::new().gateway(Fake::default())
```

```sh
# .env
PARDAKHT_FAKE=true
```

## Simulating a failure

To test how your application handles a failure, give the fake gateway an error code. Each verify then fails with that code:

```go
pardakht.New(&fake.Gateway{Fails: pardakht.UnknownResult})
```

```rust
use laravel_pardakht::Code;

PardakhtServiceProvider::new()
    .gateway(Fake { fails: Some(Code::UnknownResult), ..Default::default() })
```

```php
use Negahi\Pardakht\Code;

config(['pardakht.gateways.fake.fails' => Code::UnknownResult]);
```

The package sends its requests through Laravel's HTTP client, so you may also use the client's own fakes.

