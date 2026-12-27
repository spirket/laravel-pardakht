# صفحه‌ی انتخاب درگاه برای مشتری

درگاه‌هایی را که مبلغ سفارش را می‌پذیرند به مشتری نشان دهید.

برای اینکه مشتری درگاه را انتخاب کند، `Available` را با مبلغ سفارش فراخوانی کنید. این متد درگاه‌هایی را برمی‌گرداند که این مبلغ را می‌پذیرند:


```go
for _, gateway := range pardakht.Available(r, pardakht.Toman(250_000)) {
	fmt.Println(gateway.Name, gateway.Title, gateway.Kind, gateway.Note.Title)
	// torobpay ترب‌پی pay_later ۴ قسط ماهانه
}
```

```rust
for gateway in laravel_pardakht::available(Money::toman(250_000)).await? {
    let note = gateway.note.map(|note| note.title).unwrap_or_default();
    println!("{} {} {:?} {note}", gateway.name, gateway.title, gateway.kind);
}
```

```php
foreach (Pardakht::available(Money::toman(250_000)) as $gateway) {
    echo $gateway->name, $gateway->title, $gateway->kind->value, $gateway->note?->title;
}
```


درگاه‌هایی که مبلغ در محدوده‌ی آن‌ها نیست کنار گذاشته می‌شوند و پذیرش مبلغ از ترب‌پی و اسنپ‌پی پرسیده می‌شود. پکیج حداکثر ۵ ثانیه برای پاسخ آن‌ها صبر می‌کند. اگر در یک درگاه چند [حساب](../several/#accounts) داشته باشید، فقط اولین حسابی که مبلغ را می‌پذیرد برمی‌گردد.

برای گرفتن فهرست همه‌ی درگاه‌ها بدون ارسال درخواست، از `Gateways`، `gateways` یا `Pardakht::gateways()` استفاده کنید.

