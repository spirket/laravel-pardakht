# Keep the payments in the database

The package's two tables, which are off unless you turn them on.

With `PARDAKHT_STORE=true` the package keeps each payment in `pardakht_payments`, and each operation with its bank code in `pardakht_events`. Run the migrations after you turn it on. In Rust, add the feature: `cargo add laravel-pardakht --features store`.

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

