# Several payment gateways at once, from .env or your database

Use several gateways, or several accounts of one gateway, from the settings or from your own database.

All the gateways that you set up are active together, and the order picks one. For a second account of the same gateway, give it another name. Its variables start with that name:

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

An order without a gateway goes to `PARDAKHT_GATEWAY`, or to the first one in the list that takes the amount. With `fallback`, the next gateway is tried when a payment can't start:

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

Fallback is only for the start, when no money has moved. The payment's `gateway` tells which one took it, and a payment that has started never moves to another.

## Accounts from your own database

Give the package a function that returns your accounts, and an admin can change them without a new `.env` and without a restart:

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
			Priority: row.Priority,             // the lowest number goes first
			Limit:    pardakht.Rial(row.Limit), // of one payment; zero is no limit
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
            priority: row.priority,             // the lowest number goes first
            limit: row.limit.map(Money::rial), // of one payment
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
        priority: $row->priority, // the lowest number goes first
        limit: $row->limit === null ? null : Money::rial($row->limit), // of one payment
    )));
}
```

The function is called once in each operation, and its answer is never kept. A change works at once, also under Octane and in queue workers. In Go, `drivers.All()` comes from `github.com/spirket/laravel-pardakht/drivers` and has all gateways.

- **`settings`** has the names of the gateway's variables without the first part, in small letters: `merchant_id` for `ZARINPAL_MERCHANT_ID`. In PHP they are the names in `config/pardakht.php`. A setting that is missing never comes from `.env`. These are secrets, so encrypt the column.
- **The order picks** an account by its `name`. With the name of a driver, such as `zarinpal`, or without a gateway, it goes to the first active account by `priority` that takes the amount. `PARDAKHT_GATEWAY` has no part in it.
- **`limit`** is the most that one payment may have. A larger one goes to the next account.
- **An account that is not `active`** takes no new payment, but its old ones can still be verified and refunded. So turn an account off and never delete it, and never give its name to another one.
- **An account with a wrong setting** is left out, with an error in the log, and the others work on.
- **Without any account,** the gateways of `.env` or of your code are used. Payments that started with them can be verified later too.
- When the function fails, nothing is sent. A start fails, and a verify is `unknown`, so your job tries it again.

