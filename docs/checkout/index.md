# A checkout page where the customer chooses the gateway

Show the customer the gateways that can take this order.

`Available` returns the gateways that take an amount, for the customer to choose from. It leaves out those with other limits, asks TorobPay and SnappPay whether they take the amount, and doesn't wait more than 5 seconds for an answer:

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

`Gateways`, `gateways`, and `Pardakht::gateways()` return all of them without asking anyone. Of several [accounts](../several/#accounts) at one gateway, `Available` returns only the first that takes the amount.

