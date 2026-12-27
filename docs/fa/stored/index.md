# ذخیره‌ی پرداخت‌ها در پایگاه داده

دو جدول پکیج، که تا خودتان روشن نکنید خاموش‌اند.

با `PARDAKHT_STORE=true` پکیج هر پرداخت را در `pardakht_payments` و هر عملیات را با کد بانک در `pardakht_events` نگه می‌دارد. بعد از روشن کردنش migrationها را اجرا کنید. در Rust این feature را هم اضافه کنید: `cargo add laravel-pardakht --features store`.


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

