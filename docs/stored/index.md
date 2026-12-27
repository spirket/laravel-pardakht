# Store payments in the database

Keep payments and their events in two tables, for support and reports.

The package can keep each payment in the `pardakht_payments` table, and each operation with its bank code in `pardakht_events`. Use them for support and reports. The payment in your order is still the one that your code works with.

## Creating the tables

Copy the migration into your application, where you may change it, and run `migrate`:

```sh
laravel pardakht:publish migrations
```

```sh
laravel pardakht:publish migrations
```

```sh
php artisan vendor:publish --tag=pardakht-migrations
```

In Go, add the line that the command prints to `All` in `database/migrations/migrations.go`. In Rust, build the application again. A file that already exists isn't changed.

Then set `PARDAKHT_STORE=true`. In Rust, also turn on the feature:

```sh
cargo add laravel-pardakht --features store
```

## Reading a payment's history

You may read a stored payment, and its events in order:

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

