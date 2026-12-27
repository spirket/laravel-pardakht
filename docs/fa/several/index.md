# چند درگاه پرداخت هم‌زمان، از تنظیمات یا دیتابیس خودتان

چند درگاه، یا چند حساب از یک درگاه، از تنظیمات یا از دیتابیس خودتان.

همه‌ی درگاه‌هایی که تنظیم کرده‌اید با هم فعال‌اند و سفارش یکی را انتخاب می‌کند. برای حساب دوم از یک درگاه، اسم دیگری به آن بدهید. متغیرهایش با همان اسم شروع می‌شوند:


```go
pardakht.New(
	zarinpal.New(),                   // ZARINPAL_MERCHANT_ID
	&zarinpal.Gateway{Name: "shop2"}, // SHOP2_MERCHANT_ID
	torobpay.New(),                   // TOROBPAY_CLIENT_ID and the rest
)
```

```rust
PardakhtServiceProvider::new()
    .gateway(Zarinpal::default()) // ZARINPAL_MERCHANT_ID
    .gateway(Zarinpal { name: "shop2".into(), ..Default::default() }) // SHOP2_MERCHANT_ID
    .gateway(TorobPay::default()) // TOROBPAY_CLIENT_ID and the rest
```

```php
// config/pardakht.php, in gateways
'shop2' => [
    'driver' => Gateways\Zarinpal::class,
    'merchant_id' => env('SHOP2_MERCHANT_ID'),
],
```


سفارشی که درگاه ندارد به `PARDAKHT_GATEWAY` می‌رود، یا به اولین درگاه فهرست که مبلغ را بپذیرد. با `fallback`، اگر پرداخت شروع نشود درگاه بعدی امتحان می‌شود:


```go
pardakht.Order{
	// ...
	Gateway:  "shop2",
	Fallback: []string{"zarinpal"},
}
```

```rust
laravel_pardakht::Order {
    // ...
    gateway: "shop2".into(),
    fallback: vec!["zarinpal".into()],
    ..Default::default()
}
```

```php
new PaymentOrder(
    // ...
    gateway: 'shop2',
    fallback: ['zarinpal'],
);
```


این جایگزینی فقط برای شروع است که هنوز پولی جابه‌جا نشده. فیلد `gateway` پرداخت می‌گوید کدام درگاه آن را گرفت، و پرداختی که شروع شده هیچ‌وقت به درگاه دیگری نمی‌رود.

## حساب‌ها از دیتابیس خودتان

به پکیج یک تابع بدهید که حساب‌هایتان را برگرداند، تا ادمین بتواند بدون تغییر `.env` و بدون restart آن‌ها را عوض کند:


```go
pardakht.New().GatewaysUsing(drivers.All(), func(ctx context.Context) ([]pardakht.GatewayAccount, error) {
	rows, err := model.Query[models.GatewayRow]().Get(ctx)
	if err != nil {
		return nil, err
	}
	accounts := make([]pardakht.GatewayAccount, len(rows))
	for i, row := range rows {
		accounts[i] = pardakht.GatewayAccount{
			Name:     row.Name,       // "zarinpal-main"
			Driver:   row.Driver,     // "zarinpal"
			Settings: row.Settings.V, // {"merchant_id": "..."}
			Active:   row.Active,
			Priority: row.Priority,             // the lowest number goes first
			Limit:    pardakht.Rial(row.Limit), // of one payment; zero is no limit
		}
	}

	return accounts, nil
})
```

```rust
PardakhtServiceProvider::new().gateways_using(async || {
    let rows = GatewayRow::query().get().await?;

    Ok(rows
        .into_iter()
        .map(|row| GatewayAccount {
            name: row.name,           // "zarinpal-main"
            driver: row.driver,       // "zarinpal"
            settings: row.settings.0, // {"merchant_id": "..."}
            active: row.active,
            priority: row.priority,             // the lowest number goes first
            limit: row.limit.map(Money::rial), // of one payment
        })
        .collect())
})
```

```php
// app/Providers/AppServiceProvider.php
public function boot(): void
{
    Pardakht::gatewaysUsing(fn () => GatewayRow::all()->map(fn (GatewayRow $row) => new GatewayAccount(
        name: $row->name,         // "zarinpal-main"
        driver: $row->driver,     // "zarinpal"
        settings: $row->settings, // ['merchant_id' => '...']
        active: $row->active,
        priority: $row->priority, // the lowest number goes first
        limit: $row->limit === null ? null : Money::rial($row->limit), // of one payment
    )));
}
```


این تابع در هر عملیات یک بار صدا زده می‌شود و جوابش هیچ‌وقت نگه داشته نمی‌شود. پس هر تغییری همان لحظه اثر می‌کند، زیر Octane و در queue worker هم. در Go تابع `drivers.All()` از `github.com/spirket/laravel-pardakht/drivers` می‌آید و همه‌ی درگاه‌ها را دارد.

- **`settings`** اسم متغیرهای درگاه را بدون بخش اول و با حروف کوچک دارد: `merchant_id` برای `ZARINPAL_MERCHANT_ID`. در PHP همان اسم‌های `config/pardakht.php` است. تنظیمی که نباشد هیچ‌وقت از `.env` پر نمی‌شود. این‌ها محرمانه‌اند، پس ستونش را رمزنگاری کنید.
- **سفارش** حساب را با `name` آن انتخاب می‌کند. اگر اسم یک driver مثل `zarinpal` را بدهید، یا درگاهی ندهید، سفارش به اولین حساب فعال به ترتیب `priority` می‌رود که مبلغ را بپذیرد. `PARDAKHT_GATEWAY` در این نقشی ندارد.
- **`limit`** بیشترین مبلغ یک پرداخت است. پرداخت بزرگ‌تر به حساب بعدی می‌رود.
- **حسابی که `active` نیست** پرداخت تازه نمی‌گیرد، ولی پرداخت‌های قبلی‌اش همچنان تأیید می‌شوند و پولشان برمی‌گردد. پس حساب را خاموش کنید و هیچ‌وقت پاکش نکنید، و اسمش را به حساب دیگری ندهید.
- **حسابی که تنظیم اشتباهی دارد** کنار گذاشته می‌شود و خطایش در لاگ می‌آید، و بقیه کار می‌کنند.
- **اگر هیچ حسابی نباشد،** درگاه‌های `.env` یا کد شما استفاده می‌شوند. پرداختی هم که با آن‌ها شروع شده بعداً تأیید می‌شود.
- اگر تابع خطا بدهد، چیزی فرستاده نمی‌شود. شروع شکست می‌خورد و تأیید `unknown` می‌شود، تا job شما دوباره امتحانش کند.

