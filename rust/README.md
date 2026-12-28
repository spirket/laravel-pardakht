# laravel-pardakht

Iranian payments for [Laravel Rust](https://github.com/laravel/rust-framework) through 24 gateways, such as Mellat, Saman, Sadad, Parsian, Pasargad, Zarinpal, Zibal, Jibit, and Vandar, and buy now, pay later with 8 services, such as SnappPay, Digipay, TorobPay, Azki Vam, and Tara. Every gateway takes the same order, returns the same payment, and fails with the same codes.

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

An order takes a `payer`, with a national code, a mobile number, and the cards that may pay. `Info::enforces` tells what a gateway makes sure of, and after `verify` the payment's `payer_matched` tells whether they are who paid.

The accounts can come from your own database, with a priority and a limit for each. The function is called in each operation, so a change works at once:

```rust
use laravel_pardakht::{GatewayAccount, PardakhtServiceProvider};

let provider = PardakhtServiceProvider::new().gateways_using(async || {
    // Read them from your own table here.
    Ok(vec![GatewayAccount {
        name: "zarinpal-main".into(),
        driver: "zarinpal".into(),
        settings: [("merchant_id".into(), "...".into())].into(),
        active: true,
        ..Default::default()
    }])
});
```

Vandar, Jibit, and NextPay also have inquiries, such as `account_of`, `match_person`, and `company_of`. They and Aqaye Pardakht have payouts to an IBAN with `send_payout`.

The feature `store` keeps payments and their events in two tables. The command `pardakht:publish migrations` copies their migrations into the application, and the package never makes them by itself.

The [guide](https://github.com/spirket/laravel-pardakht#readme) has the gateways, refunds, errors, lost answers, logs, and settings, for Laravel Go and Laravel for PHP too. Start each new gateway with a small payment.
