---
name: laravel-pardakht
description: Take payments through Iranian gateways and buy now, pay later services in Laravel Go, Laravel Rust, or Laravel PHP with spirket/laravel-pardakht (Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, PayStar, Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, Shepa, ParsPal, IranDargah, Payfa, Sepordeh, SnappPay, Digipay, TorobPay, Azki Vam, Tara, Bajet, Vibe, Etebarino). Use for starting and verifying payments, callbacks, refunds, installments, payment errors, card, IBAN, and Shahkar inquiries, and payouts to an IBAN.
---

# Iranian payments

- Make amounts with `pardakht.Toman(n)` or `pardakht.Rial(n)` (Go), `Money::toman(n)` or `Money::rial(n)` (Rust and PHP). Never convert by hand.
- The flow is start, save the payment, redirect, verify in the callback, settle, save again. Call settle after every verify: it does nothing at the gateways that settle by themselves, and Mellat, AsanPardakht, and SnappPay give the money back without it.
- Save the whole payment as JSON with the order, and also the payment that a failed verify returns (`payment` in Go, `error.payment` in Rust, `$e->payment` in PHP). In a PHP model, cast the column to it: `'payment' => Payment::class`. `Refund`, `Payout`, and the answers of inquiries work the same way, and all have `toArray()` and `fromArray()`.
- Give verify the saved payment, never an amount or an id from the callback.
- The callback route needs `GET` and `POST`, no CSRF check, and no login.
- Use a new order id for each try. Deliver the order once, by the order's own `paid_at`, because the callback can come twice.
- The status `unknown` and the code `in_progress` mean that nobody knows yet. Don't tell the customer that the payment failed. Verify again from a job, with a nil, `None`, or null callback.
- Go and Rust list the gateways in `pardakht.New(...)` or `PardakhtServiceProvider::new().gateway(...)`. In PHP a gateway is active when its settings are in `.env`. All of them can be active at once, and the order's `gateway` picks one.
- A second account of one gateway has its own name, such as `shop2`, and its variables start with it: `SHOP2_MERCHANT_ID`.
- Accounts can come from the application's own table: `pardakht.New(...).GatewaysUsing(drivers.All(), func(ctx) ([]pardakht.GatewayAccount, error))` in Go, `PardakhtServiceProvider::new().gateways_using(async || ...)` in Rust, and `Pardakht::gatewaysUsing(fn () => [new GatewayAccount(...)])` in a service provider's `boot` in PHP. Each has a name, driver, settings, active, priority (the lowest goes first), and limit. It is called in each operation, so don't cache its answer. Turn an account off and never delete it, because its old payments still need it.
- For an SPA, answer with `redirect_url` and `redirect_fields` of the payment. The browser posts a form when there are fields, and only opens the address when there are none. `redirect` is for pages that the server makes.
- When only one person may pay, give the order a `payer` (national code, mobile, allowed cards), and offer only gateways whose info `enforces` it. After verify, look at `payer_matched`: a payment with `no` is still paid, so don't deliver and give the money back. `unknown` proves nothing.
- Never send the whole payment to a browser: with a payer it has the hashes of the cards.
- The package loads no migrations. For `PARDAKHT_STORE`, copy them, also after an upgrade, with `php artisan vendor:publish --tag=pardakht-migrations`, or `laravel pardakht:publish migrations` in Go and Rust.
- TorobPay needs the items, and the customer's name, mobile, province, city, address, and postal code. SnappPay, Azki Vam, and Tara need the items and the mobile. Vibe and Etebarino need the items. Digipay needs the mobile, and items for buy now, pay later. Items, tax, and shipping less the discount must be the amount.
- Check errors by code, such as `invalid_ip` or `canceled`, and not by the bank's own code.
- Not every gateway has reverse, refund, and status. The table in the README tells: only what has a ✓ is in the package, and the others fail with `unsupported`. Refunds at Zibal need `ZIBAL_ACCESS_TOKEN` and `ZIBAL_ACCOUNT_ID`. Mellat refunds only after settle, and the id of a refund must not be the id of an order.
- Save a refund or a payout with its own id before sending it, and use that id again when a job repeats it: the package sends an id once, and a repeat gets the first answer. After `unknown`, ask for the status and never make another id for the same money. The package doesn't check the sum of several refunds of one payment.
- Vandar, Jibit, and NextPay also have inquiries and payouts, and Aqaye Pardakht has payouts, with settings of their own (`VANDAR_BUSINESS` and `VANDAR_REFRESH_TOKEN`, `JIBIT_INQUIRY_*`, `JIBIT_PAYOUT_*`, `NEXTPAY_INQUIRY_API`, `NEXTPAY_WID` and `NEXTPAY_AUTH`, `AQAYEPARDAKHT_ACCOUNT` and `AQAYEPARDAKHT_CODE`). A payout at NextPay needs the owner's name as `name` in `extra`. Go has `AccountOf`, `Match`, `IdentityOf`, `AddressOf`, `PhotosOf` (only Vandar), `ForeignerOf`, `CompanyOf`, `SignersOf` (Vandar and Jibit), `BalanceOf`, `SendPayout`, `PayoutStatus`, and `CancelPayout`. Rust has the same in snake case, with `match_person` for `Match`, and PHP has them on `Pardakht` in camel case.
- `Match` that finds two different people returns `matched` false, and a number that nobody has is the error `not_found`. Each inquiry costs a fee, so keep the answer.
- Save a payout, also the one in the error. Never send one again after `unknown`: ask for its status some minutes later, and only after `failed` or `canceled` send one with a new id.
- Vandar replaces its refresh token at each use and the newest is only in the cache. The cache must be shared and keep its data, and a daily `BalanceOf` keeps the token alive.
- For development use the `fake` gateway, which refuses to work in production.
