# laravel-pardakht

Iranian payments for [Laravel Rust](https://github.com/laravel/rust-framework) through Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, and PayStar, and buy now, pay later with Digipay and TorobPay. Every gateway takes the same order, returns the same payment, and fails with the same codes.

Add the gateways to the application's providers, and their settings to `.env`:

```rust
use laravel::Application;
use laravel_pardakht::PardakhtServiceProvider;
use laravel_pardakht::gateways::{TorobPay, Zarinpal};

# fn configure() -> laravel::foundation::ApplicationBuilder {
Application::configure().with_providers(|providers| {
    providers.add(
        PardakhtServiceProvider::new()
            .gateway(Zarinpal::default()) // ZARINPAL_MERCHANT_ID
            .gateway(TorobPay::default()), // TOROBPAY_CLIENT_ID and the rest
    );
})
# }
```

Start a payment, save it, and send the customer to the gateway:

```rust,no_run
use laravel_pardakht::{Money, Order, redirect, start};

# async fn pay() -> laravel::Result<laravel::http::Response> {
let payment = start(Order {
    id: "1001".into(),
    amount: Money::toman(250_000),
    callback_url: "https://shop.example/payments/callback".into(),
    ..Default::default()
})
.await?;

Ok(redirect(&payment))
# }
```

When the customer comes back, verify the payment that you saved. The money is yours only when it returns `Ok`:

```rust,no_run
# use laravel_pardakht::Payment;
use laravel_pardakht::{Callback, settle, verify};

# async fn callback(saved: Payment, request: laravel::http::Request) -> laravel::Result<()> {
let payment = verify(&saved, Callback::from(&request)).await?;
let payment = settle(&payment).await?;
println!("{}", payment.tracking_code);
# Ok(())
# }
```

The feature `store` keeps payments and their events in two tables.

The [guide](https://github.com/spirket/laravel-pardakht#readme) has the gateways, refunds, errors, lost answers, logs, and settings, for Laravel Go and Laravel for PHP too. The tests run on answers written from each gateway's documentation, and no real merchant account was used, so try your gateway with a small payment first.
