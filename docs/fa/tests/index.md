# تست پرداخت با درگاه fake

هنگام توسعه بدون بانک پرداخت بگیرید و در تست، پرداخت را ناموفق کنید.

درگاه `fake` پرداخت را بدون بانک انجام می‌دهد. مشتری بلافاصله برمی‌گردد و پرداخت انجام شده است. اگر سفارش `payer` داشته باشد، پرداخت‌کننده همان شخص است. این درگاه در محیط production کار نمی‌کند.

## استفاده از درگاه fake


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


## شبیه‌سازی خطا

برای آزمایش رفتار برنامه هنگام خطا، یک کد خطا به درگاه fake بدهید. هر تایید با همان کد ناموفق می‌شود:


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


پکیج درخواست‌ها را با HTTP client لاراول ارسال می‌کند، بنابراین از fakeهای خود آن هم می‌توانید استفاده کنید.

