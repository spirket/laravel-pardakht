# Use multiple payment gateways in Laravel

Use several gateways, or several accounts at one gateway, from .env or from your own database.

All the gateways that you configure are active together, and each order may choose one. For a second account at the same gateway, give it a name of its own. Its variables start with that name:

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

An order that names no gateway goes to `PARDAKHT_GATEWAY`, or to the first gateway that takes its amount. To try another gateway when a payment can't start, list it in `fallback`:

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

The package uses `fallback` only for the start, when no money has moved. The `gateway` field of the payment tells which gateway took it. A payment that has started never moves to another gateway.

## Accounts from your database

You may keep the accounts in your database, so that an admin can change them without a new release or a restart. Give the package a function that returns them:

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

The package calls this function once in each operation and never keeps the result. A change applies at once, even under Octane and in queue workers. In Go, `drivers.All()` comes from `github.com/spirket/laravel-pardakht/drivers` and has every gateway.

- **`settings`** has the gateway's variables in lowercase, without the prefix: `merchant_id` for `ZARINPAL_MERCHANT_ID`. In PHP, they are the names in `config/pardakht.php`. A missing setting isn't read from `.env`.
- **Choosing an account:** an order may name an account. An order that names a driver, such as `zarinpal`, or no gateway goes to the first active account by `priority` that takes the amount. `PARDAKHT_GATEWAY` isn't used.
- **`limit`** is the largest amount of one payment. A larger payment goes to the next account.
- **`active`:** an inactive account takes no new payments, but you can still verify and refund its old ones.
- **Errors:** an account with a wrong setting is skipped, with an error in the log. If the function fails, nothing is sent: a start fails, and a verify is `unknown`, so that your job tries it again.
- **No accounts:** if the function returns none, the package uses the gateways from `.env` or your code.

> [!WARNING]
> Encrypt the `settings` column, because it has your keys. To stop using an account, make it inactive. Don't delete it or give its name to another account, because its old payments need it.

If your application has several tenants and their accounts have the same names, give each tenant its own cache prefix. The package keeps locks, access tokens, and verified payments in the cache by the name of the account.

