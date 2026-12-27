---
name: laravel-pardakht
description: Take payments through Iranian gateways and buy now, pay later services in Laravel Go, Laravel Rust, or Laravel PHP with spirket/laravel-pardakht (Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, PayStar, Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, Shepa, ParsPal, IranDargah, Payfa, Sepordeh, SnappPay, Digipay, TorobPay, Azki Vam, Tara, Bajet, Vibe, Etebarino). Use for starting and verifying payments, callbacks, refunds, installments, and payment errors.
---

# Iranian payments

- Make amounts with `pardakht.Toman(n)` or `pardakht.Rial(n)` (Go), `Money::toman(n)` or `Money::rial(n)` (Rust and PHP). Never convert by hand.
- The flow is start, save the payment, redirect, verify in the callback, settle, save again. Call settle after every verify: it does nothing at the gateways that settle by themselves, and Mellat, AsanPardakht, and SnappPay give the money back without it.
- Save the whole payment as JSON with the order, and also the payment that a failed verify returns (`payment` in Go, `error.payment` in Rust, `$e->payment` in PHP).
- Give verify the saved payment, never an amount or an id from the callback.
- The callback route needs `GET` and `POST`, no CSRF check, and no login.
- Use a new order id for each try. Deliver the order once, by the order's own `paid_at`, because the callback can come twice.
- The status `unknown` and the code `in_progress` mean that nobody knows yet. Don't tell the customer that the payment failed. Verify again from a job, with a nil, `None`, or null callback.
- Go and Rust list the gateways in `pardakht.New(...)` or `PardakhtServiceProvider::new().gateway(...)`. In PHP a gateway is active when its settings are in `.env`. All of them can be active at once, and the order's `gateway` picks one.
- A second account of one gateway has its own name, such as `shop2`, and its variables start with it: `SHOP2_MERCHANT_ID`.
- TorobPay needs the items, and the customer's name, mobile, province, city, address, and postal code. SnappPay, Azki Vam, and Tara need the items and the mobile. Vibe and Etebarino need the items. Digipay needs the mobile, and items for buy now, pay later. Items, tax, and shipping less the discount must be the amount.
- Check errors by code, such as `invalid_ip` or `canceled`, and not by the bank's own code.
- Not every gateway has reverse, refund, and status. The table in the README tells, and the others fail with `unsupported`.
- For development use the `fake` gateway, which refuses to work in production.
