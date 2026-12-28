# استفاده از چند درگاه پرداخت در لاراول

چند درگاه یا چند حساب از یک درگاه، از ‎.env‎ یا از دیتابیس خودتان.

همه‌ی درگاه‌هایی که تنظیم کرده‌اید هم‌زمان فعال‌اند و هر سفارش می‌تواند یکی را انتخاب کند. برای حساب دوم در یک درگاه، نامی جداگانه به آن بدهید. متغیرهای آن با همین نام شروع می‌شوند:


```go
pardakht.New(
	zarinpal.New(),                   // ZARINPAL_MERCHANT_ID
	&zarinpal.Gateway{Name: "shop2"}, // SHOP2_MERCHANT_ID
	torobpay.New(),                   // متغیر TOROBPAY_CLIENT_ID و بقیه
)
```

```rust
PardakhtServiceProvider::new()
    .gateway(Zarinpal::default()) // ZARINPAL_MERCHANT_ID
    .gateway(Zarinpal { name: "shop2".into(), ..Default::default() }) // SHOP2_MERCHANT_ID
    .gateway(TorobPay::default()) // متغیر TOROBPAY_CLIENT_ID و بقیه
```

```php
// فایل config/pardakht.php، در gateways
'shop2' => [
    'driver' => Gateways\Zarinpal::class,
    'merchant_id' => env('SHOP2_MERCHANT_ID'),
],
```


سفارشی که درگاه آن مشخص نشده است به `PARDAKHT_GATEWAY` می‌رود یا به اولین درگاهی که مبلغ را می‌پذیرد. برای اینکه در صورت شروع نشدن پرداخت، درگاه دیگری امتحان شود، آن را در `fallback` بنویسید:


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


پکیج از `fallback` فقط هنگام شروع پرداخت استفاده می‌کند که هنوز پولی جابه‌جا نشده است. فیلد `gateway` در پرداخت مشخص می‌کند کدام درگاه آن را پذیرفته است. پرداختی که شروع شده هیچ‌وقت به درگاه دیگری منتقل نمی‌شود.

## حساب‌ها در دیتابیس

می‌توانید حساب‌ها را در دیتابیس نگه دارید تا مدیر سایت بدون انتشار نسخه‌ی جدید یا راه‌اندازی دوباره آن‌ها را تغییر دهد. تابعی به پکیج بدهید که حساب‌ها را برگرداند:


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
			Priority: row.Priority,             // کمترین عدد اول است
			Limit:    pardakht.Rial(row.Limit), // برای هر پرداخت؛ صفر یعنی بدون سقف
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
            priority: row.priority,             // کمترین عدد اول است
            limit: row.limit.map(Money::rial), // برای هر پرداخت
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
        priority: $row->priority, // کمترین عدد اول است
        limit: $row->limit === null ? null : Money::rial($row->limit), // برای هر پرداخت
    )));
}
```


پکیج این تابع را در هر عملیات یک بار فراخوانی می‌کند و نتیجه را نگه نمی‌دارد. هر تغییری بلافاصله اعمال می‌شود، حتی در Octane و queue workerها. در Go، تابع `drivers.All()` از `github.com/spirket/laravel-pardakht/drivers` می‌آید و همه‌ی درگاه‌ها را دارد.

- **`settings`** متغیرهای درگاه را با حروف کوچک و بدون پیشوند دارد: `merchant_id` برای `ZARINPAL_MERCHANT_ID`. در PHP، نام‌ها همان نام‌های `config/pardakht.php` هستند. تنظیمی که نوشته نشده باشد از `.env` خوانده نمی‌شود.
- **انتخاب حساب:** سفارش می‌تواند نام یک حساب را داشته باشد. سفارشی که نام یک درایور مانند `zarinpal` را دارد یا درگاهی ندارد، به اولین حساب فعال به ترتیب `priority` می‌رود که مبلغ را بپذیرد. از `PARDAKHT_GATEWAY` استفاده نمی‌شود.
- **`limit`** بیشترین مبلغ یک پرداخت است. پرداخت بزرگ‌تر به حساب بعدی می‌رود.
- **`active`:** حساب غیرفعال پرداخت جدید نمی‌گیرد، اما پرداخت‌های قبلی آن را همچنان می‌توانید تایید یا مسترد کنید.
- **خطاها:** حسابی که تنظیمات اشتباه دارد کنار گذاشته می‌شود و خطای آن در لاگ می‌آید. اگر تابع خطا بدهد، چیزی ارسال نمی‌شود: شروع پرداخت ناموفق است و تایید `unknown` می‌شود تا job شما دوباره آن را امتحان کند.
- **بدون حساب:** اگر تابع حسابی برنگرداند، پکیج از درگاه‌های `.env` یا کد شما استفاده می‌کند.

> [!WARNING]
> ستون `settings` را رمزنگاری کنید، چون کلیدهای شما در آن است. برای کنار گذاشتن یک حساب، آن را غیرفعال کنید. حساب را حذف نکنید و نام آن را به حساب دیگری ندهید، چون پرداخت‌های قبلی به آن نیاز دارند.

اگر برنامه‌ی شما چند مشتری (tenant) جدا دارد و نام حساب‌های آن‌ها یکی است، برای هر کدام یک پیشوند کش جدا بگذارید. پکیج قفل‌ها، توکن‌های دسترسی و پرداخت‌های تاییدشده را با نام حساب در کش نگه می‌دارد.

