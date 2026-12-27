# ذخیره‌ی پرداخت‌ها در پایگاه داده

دو جدول پکیج، که تا خودتان روشن نکنید خاموش‌اند.

با `PARDAKHT_STORE=true` پکیج هر پرداخت را در `pardakht_payments` و هر عملیات را با کد بانک در `pardakht_events` نگه می‌دارد. در Rust این feature را هم اضافه کنید: `cargo add laravel-pardakht --features store`.

پکیج هیچ‌وقت خودش جدولی نمی‌سازد. migration آن را به برنامه‌ی خودتان کپی کنید، که آنجا می‌توانید تغییرش هم بدهید، و `migrate` را اجرا کنید:


| | |
| --- | --- |
| **Go** | `laravel pardakht:publish migrations` |
| **Rust** | `laravel pardakht:publish migrations` |
| **PHP** | `php artisan vendor:publish --tag=pardakht-migrations` |


در Go خطی را که دستور نشان می‌دهد به `All` در `database/migrations/migrations.go` اضافه کنید. در Rust برنامه را دوباره build کنید. فایلی که از قبل باشد عوض نمی‌شود.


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


این برای پشتیبانی و گزارش است و اجباری نیست. رویدادها به ترتیب می‌گویند چه بر سر یک پرداخت آمده است.

