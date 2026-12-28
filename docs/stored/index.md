# Store payments in the database

Keep payments and their events in two tables, for support and reports.

The package can keep each payment in the `pardakht_payments` table, and each operation with its bank code in `pardakht_events`. Use them for support and reports. The payment in your order is still the one that your code works with.

## Creating the tables

Copy the migrations into your application, where you may change them, and run `migrate`:

```sh
laravel pardakht:publish migrations
```

```sh
laravel pardakht:publish migrations
```

```sh
php artisan vendor:publish --tag=pardakht-migrations
```

In Go, add the lines that the command prints to `All` in `database/migrations/migrations.go`. In Rust, build the application again. A file that already exists isn't changed, so run the command again after an upgrade to get the new ones.

In Go, the `DATABASE_URL` of a MariaDB server begins with `mariadb://`, and not with `mysql://`.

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

## Finding open payments

The [job for lost answers](../lost/index.md) can find its payments in the table. The table has an index for this query, so it stays fast with millions of payments:

```go
hourAgo := time.Now().Add(-time.Hour)
ids, err := db.Table("pardakht_payments").
	WhereIn("status", []string{"pending", "unknown"}).
	WhereGt("updated_at", hourAgo).
	WhereGt("created_at", hourAgo).
	Pluck[string](ctx, "payment_id")
```

```rust
use laravel::db::{self, col};
use laravel::time::ToSpan;

let hour_ago = laravel::now() - 1.hour();
let ids: Vec<String> = db::table("pardakht_payments")
    .filter(col("status").is_in(["pending", "unknown"]))
    .filter(col("updated_at").gt(&hour_ago) & col("created_at").gt(&hour_ago))
    .pluck("payment_id")
    .await?;
```

```php
$ids = DB::table('pardakht_payments')
    ->whereIn('status', ['pending', 'unknown'])
    ->where('updated_at', '>', now()->subHour())
    ->where('created_at', '>', now()->subHour())
    ->pluck('payment_id');
```

Then verify each payment, as in [Lost answers](../lost/index.md). Use the payment of your order, or the one that `find` returns if the order doesn't have it.

## Deleting old events

The package never deletes a row. If you don't need the old events, delete them once a day:

```go
_, err := db.Table("pardakht_events").WhereLt("created_at", time.Now().AddDate(-1, 0, 0)).Delete(ctx)
```

```rust
db::table("pardakht_events").filter(col("created_at").lt(laravel::now() - 1.year())).delete().await?;
```

```php
DB::table('pardakht_events')->where('created_at', '<', now()->subYear())->delete();
```

Keep the events at least as long as you may refund a payment. If the table is already large, delete one month at a time at first.

