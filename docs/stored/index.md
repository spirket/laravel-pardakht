# Keep the payments in the database

The package's two tables, which exist only when you publish their migration.

With `PARDAKHT_STORE=true` the package keeps each payment in `pardakht_payments`, and each operation with its bank code in `pardakht_events`. In Rust, add the feature: `cargo add laravel-pardakht --features store`.

The package never makes a table by itself. Copy its migration into your application, where you can change it, and run `migrate`:

| | |
| --- | --- |
| **Go** | `laravel pardakht:publish migrations` |
| **Rust** | `laravel pardakht:publish migrations` |
| **PHP** | `php artisan vendor:publish --tag=pardakht-migrations` |

In Go, add the line that the command prints to `All` in `database/migrations/migrations.go`. In Rust, build the application again. A file that is already there stays as it is.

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

It is for support and reports, and it isn't required. The events tell what happened to a payment, in order.

