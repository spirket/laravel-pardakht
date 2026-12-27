# ذخیره‌ی پرداخت‌ها در دیتابیس

پرداخت‌ها و ایونت‌های آن‌ها را برای پشتیبانی و گزارش در دو جدول نگه دارید.

پکیج می‌تواند هر پرداخت را در جدول `pardakht_payments` و هر عملیات را همراه کد بانک در جدول `pardakht_events` نگه دارد. از این جدول‌ها برای پشتیبانی و گزارش استفاده کنید. کد شما همچنان با پرداختی کار می‌کند که در سفارش ذخیره شده است.

## ساختن جدول‌ها

مایگریشن را در برنامه‌ی خود منتشر کنید، در صورت نیاز آن را تغییر دهید و `migrate` را اجرا کنید:


```sh
laravel pardakht:publish migrations
```

```sh
laravel pardakht:publish migrations
```

```sh
php artisan vendor:publish --tag=pardakht-migrations
```


در Go، خطی را که دستور نمایش می‌دهد به `All` در `database/migrations/migrations.go` اضافه کنید. در Rust، برنامه را دوباره build کنید. فایلی که از قبل وجود داشته باشد تغییر نمی‌کند.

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


