# چند درگاه پرداخت هم‌زمان

چند درگاه، یا چند حساب از یک درگاه، هر کدام با اسم خودش.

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


سفارشی که درگاه ندارد به `PARDAKHT_GATEWAY` می‌رود، یا به اولین درگاه فهرست. با `fallback`، اگر پرداخت شروع نشود درگاه بعدی امتحان می‌شود:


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

