# ذخیره‌ی پرداخت‌ها در دیتابیس

پرداخت‌ها و ایونت‌های آن‌ها را برای پشتیبانی و گزارش در دو جدول نگه دارید.

پکیج می‌تواند هر پرداخت را در جدول `pardakht_payments` و هر عملیات را همراه کد بانک در جدول `pardakht_events` نگه دارد. از این جدول‌ها برای پشتیبانی و گزارش استفاده کنید. کد شما همچنان با پرداختی کار می‌کند که در سفارش ذخیره شده است.

## ساختن جدول‌ها

مایگریشن‌ها را در برنامه‌ی خود منتشر کنید، در صورت نیاز آن‌ها را تغییر دهید و `migrate` را اجرا کنید:


```sh
laravel pardakht:publish migrations
```

```sh
laravel pardakht:publish migrations
```

```sh
php artisan vendor:publish --tag=pardakht-migrations
```


در Go، خط‌هایی را که دستور نمایش می‌دهد به `All` در `database/migrations/migrations.go` اضافه کنید. در Rust، برنامه را دوباره build کنید. فایلی که از قبل وجود داشته باشد تغییر نمی‌کند، پس بعد از به‌روزرسانی پکیج دستور را دوباره اجرا کنید تا مایگریشن‌های جدید اضافه شوند.

در Go، مقدار `DATABASE_URL` برای سرور MariaDB با `mariadb://` شروع می‌شود، نه با `mysql://`.

سپس `PARDAKHT_STORE=true` را تنظیم کنید. در Rust این feature را هم فعال کنید:


```sh
cargo add laravel-pardakht --features store
```


## خواندن سابقه‌ی یک پرداخت

پرداخت ذخیره‌شده و ایونت‌های آن را به ترتیب می‌توانید بخوانید:


```go
payment, err := pardakht.Find(ctx, id)
events, err := pardakht.History(ctx, id)
```

```rust
let payment = laravel_pardakht::find(&id).await?;
let events = laravel_pardakht::history(&id).await?;
```

```php
$payment = Pardakht::find($id);
$events = Pardakht::history($id);
```


## پیدا کردن پرداخت‌های باز

job مربوط به [پاسخ نرسیده](../lost/index.md) می‌تواند پرداخت‌های خود را در این جدول پیدا کند. جدول برای این کوئری ایندکس دارد، پس با میلیون‌ها پرداخت هم سریع می‌ماند:


```go
hourAgo := time.Now().Add(-time.Hour)
ids, err := db.Table("pardakht_payments").
	WhereIn("status", []string{"pending", "unknown"}).
	WhereGt("updated_at", hourAgo).
	WhereGt("created_at", hourAgo).
	Pluck[string](ctx, "payment_id")
```

```rust
use laravel::db::{self, col};
use laravel::time::ToSpan;

let hour_ago = laravel::now() - 1.hour();
let ids: Vec<String> = db::table("pardakht_payments")
    .filter(col("status").is_in(["pending", "unknown"]))
    .filter(col("updated_at").gt(&hour_ago) & col("created_at").gt(&hour_ago))
    .pluck("payment_id")
    .await?;
```

```php
$ids = DB::table('pardakht_payments')
    ->whereIn('status', ['pending', 'unknown'])
    ->where('updated_at', '>', now()->subHour())
    ->where('created_at', '>', now()->subHour())
    ->pluck('payment_id');
```


سپس هر پرداخت را مانند بخش [پاسخ نرسیده](../lost/index.md) تایید کنید. پرداختی را به کار ببرید که در سفارش ذخیره شده است. اگر سفارش آن را ندارد، از پرداختی که `find` برمی‌گرداند استفاده کنید.

## پاک کردن ایونت‌های قدیمی

پکیج هیچ ردیفی را پاک نمی‌کند. اگر به ایونت‌های قدیمی نیاز ندارید، آن‌ها را روزی یک بار پاک کنید:


```go
_, err := db.Table("pardakht_events").WhereLt("created_at", time.Now().AddDate(-1, 0, 0)).Delete(ctx)
```

```rust
db::table("pardakht_events").filter(col("created_at").lt(laravel::now() - 1.year())).delete().await?;
```

```php
DB::table('pardakht_events')->where('created_at', '<', now()->subYear())->delete();
```


ایونت‌ها را دست‌کم تا زمانی نگه دارید که ممکن است پرداختی را مسترد کنید. اگر جدول از قبل بزرگ شده است، بار اول هر بار یک ماه را پاک کنید.



