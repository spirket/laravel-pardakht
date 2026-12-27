# Build a checkout page with a choice of gateways

Show the customer the gateways that can take the amount of the order.

To let the customer choose a gateway, call `Available` with the amount. It returns the gateways that can take this amount:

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

It leaves out the gateways whose limits don't fit, and asks TorobPay and SnappPay whether they accept the amount. It waits at most 5 seconds for their answers. If you have several [accounts](../several/#accounts) at one gateway, it returns only the first one that takes the amount.

To list every gateway without a request, use `Gateways`, `gateways`, or `Pardakht::gateways()`.

