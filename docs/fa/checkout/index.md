# صفحه‌ی انتخاب درگاه برای مشتری

درگاه‌هایی را که می‌توانند این سفارش را بگیرند به مشتری نشان دهید.

`Available` درگاه‌هایی را برمی‌گرداند که این مبلغ را می‌پذیرند، تا مشتری انتخاب کند. درگاه‌هایی با محدوده‌ی دیگر را کنار می‌گذارد، از ترب‌پی و اسنپ‌پی می‌پرسد که این مبلغ را قبول می‌کنند یا نه، و برای پاسخ بیشتر از ۵ ثانیه صبر نمی‌کند:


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


`Gateways`، `gateways` و `Pardakht::gateways()` همه را بدون پرسیدن از کسی برمی‌گردانند. اگر از یک درگاه چند [حساب](../several/#accounts) داشته باشید، `Available` فقط اولین حسابی را برمی‌گرداند که مبلغ را می‌پذیرد.

