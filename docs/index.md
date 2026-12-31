# Laravel Pardakht — Iranian payment gateways and BNPL

Connect Laravel to 24 Iranian payment gateways and 8 buy now, pay later services. Follow the checkout and payment verification flow in PHP, Go or Rust.

32 gateways and credit services with one kind of payment, one set of errors, and clear rules for answers that never arrive.

- [Install Laravel Pardakht in PHP, Go, or Rust](https://spirket.github.io/laravel-pardakht/install/index.md): Add the package to an application in Laravel for PHP, Laravel Go, or Laravel Rust, and register its gateways.
- [Take a payment in Laravel through an Iranian gateway](https://spirket.github.io/laravel-pardakht/pay/index.md): Start a payment, send the customer to the gateway, and verify the payment when they come back.
- [Iranian payment gateways for Laravel: Saman, Zarinpal, Zibal, and 29 more](https://spirket.github.io/laravel-pardakht/gateways/index.md): The 32 supported gateways, what each one can do, its limits, and the variables that it needs.
- [Use multiple payment gateways in Laravel](https://spirket.github.io/laravel-pardakht/several/index.md): Use several gateways, or several accounts at one gateway, from .env or from your own database.
- [Build a checkout page with a choice of gateways](https://spirket.github.io/laravel-pardakht/checkout/index.md): Show the customer the gateways that can take the amount of the order.
- [Check who paid: national code, mobile number, and allowed cards](https://spirket.github.io/laravel-pardakht/payer/index.md): Find out whether the money came from the customer's own card, at the gateways that can check it.
- [Buy now, pay later with Digipay, TorobPay, SnappPay, and 5 more](https://spirket.github.io/laravel-pardakht/bnpl/index.md): Take payments in installments through a credit service, with the items and the customer of the order.
- [Refund, reverse, and settle a payment](https://spirket.github.io/laravel-pardakht/refunds/index.md): Return money, reverse a payment, settle it, and tell a credit service about a delivery or a return.
- [Card, IBAN, and Shahkar inquiries with Vandar, Jibit, and NextPay](https://spirket.github.io/laravel-pardakht/inquiries/index.md): Find out who owns a card, an IBAN, or a national code, and whether two of them belong to one person.
- [Payouts to an IBAN with Vandar, Jibit, NextPay, and Aqaye Pardakht](https://spirket.github.io/laravel-pardakht/payouts/index.md): Send money to an IBAN once, follow it, and handle a lost answer safely.
- [Payment statuses](https://spirket.github.io/laravel-pardakht/statuses/index.md): The nine statuses of a payment, and what to do for each one.
- [Handle payment errors in Laravel](https://spirket.github.io/laravel-pardakht/errors/index.md): The type of every error, the 33 codes of the package, and the gateway's own code beside them.
- [Handle a lost answer from a gateway](https://spirket.github.io/laravel-pardakht/lost/index.md): Verify a payment again from a job when the gateway's answer didn't arrive.
- [Payment logs](https://spirket.github.io/laravel-pardakht/logs/index.md): Every request, answer, and callback in the log, without keys, tokens, or whole card numbers.
- [Events for payments and refunds](https://spirket.github.io/laravel-pardakht/events/index.md): Listen for payments that were started, paid, or refunded, and for failures.
- [Store payments in the database](https://spirket.github.io/laravel-pardakht/stored/index.md): Keep payments and their events in two tables, for support and reports.
- [Test payments with a fake gateway](https://spirket.github.io/laravel-pardakht/tests/index.md): Take payments without a bank during development, and make them fail in a test.
- [Add a custom payment gateway](https://spirket.github.io/laravel-pardakht/custom/index.md): Add a gateway that the package doesn't have, with the same locks, logs, events, and statuses.
- [Configure Laravel Pardakht](https://spirket.github.io/laravel-pardakht/settings/index.md): Look up Laravel Pardakht environment variables and defaults for payment gateways, callbacks and stored transactions.
- [Prepare a gateway for production](https://spirket.github.io/laravel-pardakht/live/index.md): What to check before real customers pay through a new gateway.
- [Migrate from shetabit/payment (multipay) to Laravel Pardakht](https://spirket.github.io/laravel-pardakht/migrate/index.md): Move a Laravel application from shetabit/payment or shetabit/multipay: the settings of each gateway, the start, the verification, and open payments.
- [Upgrade Laravel Pardakht](https://spirket.github.io/laravel-pardakht/upgrade/index.md): Check the migrations and changes to refunds and payouts required when upgrading Laravel Pardakht.
