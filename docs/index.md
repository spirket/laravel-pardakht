# Laravel Pardakht: Iranian payment gateways and BNPL for PHP, Golang, and Rust

Payments through Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, and 18 more Iranian gateways, and buy now, pay later with Digipay, TorobPay, SnappPay, and 5 more services, for Laravel PHP, Laravel Go (Golang), and Laravel Rust.

32 gateways and credit services with one kind of payment, one set of errors, and rules for the answers that go wrong.

- [Install Laravel Pardakht in PHP, Go, or Rust](https://spirket.github.io/laravel-pardakht/install/index.md): Add the package to an application in Laravel Go, Laravel Rust, or Laravel for PHP, and list its gateways.
- [Take a payment in Laravel through an Iranian gateway](https://spirket.github.io/laravel-pardakht/pay/index.md): Start a payment, send the customer to the bank, and verify it when they come back.
- [Iranian payment gateways for Laravel: Saman, Zarinpal, Zibal, and 29 more](https://spirket.github.io/laravel-pardakht/gateways/index.md): The 32 gateways, the variables that each one needs, its limits, and what it can do after a payment.
- [Several payment gateways at once, from .env or your database](https://spirket.github.io/laravel-pardakht/several/index.md): Use several gateways, or several accounts of one gateway, from the settings or from your own database.
- [A checkout page where the customer chooses the gateway](https://spirket.github.io/laravel-pardakht/checkout/index.md): Show the customer the gateways that can take this order.
- [Make sure who paid: national code, mobile number, and allowed cards](https://spirket.github.io/laravel-pardakht/payer/index.md): Give the order a payer, see which gateway enforces it, and learn from verify whether they are who paid.
- [Buy now, pay later with Digipay, TorobPay, SnappPay, and 5 more](https://spirket.github.io/laravel-pardakht/bnpl/index.md): A credit service is a gateway that asks for more about the order.
- [Refund, reverse, and settle a payment](https://spirket.github.io/laravel-pardakht/refunds/index.md): Reverse, refund, settle, deliver, and update, where the gateway has them.
- [Card, IBAN, and Shahkar inquiries in Laravel with Vandar, Jibit, and NextPay](https://spirket.github.io/laravel-pardakht/inquiries/index.md): Ask whose a card, an IBAN, or a national code is, and whether two of them belong together.
- [Send money to an IBAN with Vandar, Jibit, NextPay, and Aqaye Pardakht](https://spirket.github.io/laravel-pardakht/payouts/index.md): Send money to an IBAN once, follow it, and know what to do when the answer is lost.
- [The statuses of a payment](https://spirket.github.io/laravel-pardakht/statuses/index.md): The nine statuses, and what to do at each one.
- [Errors of a payment](https://spirket.github.io/laravel-pardakht/errors/index.md): About 650 codes of the gateways become 33, with the bank's own code and message beside them.
- [When the gateway's answer is lost](https://spirket.github.io/laravel-pardakht/lost/index.md): When a verify has no answer the status is unknown, and a job verifies again.
- [Logs of every request to a gateway](https://spirket.github.io/laravel-pardakht/logs/index.md): Every request and answer, without keys, tokens, or whole card numbers.
- [Events for payments and refunds](https://spirket.github.io/laravel-pardakht/events/index.md): Listen for each payment that was started, paid, or refunded, and for each failure.
- [Keep the payments in the database](https://spirket.github.io/laravel-pardakht/stored/index.md): The package's two tables, which exist only when you publish their migration.
- [A fake gateway for development and tests](https://spirket.github.io/laravel-pardakht/tests/index.md): The fake gateway pays without a bank, and fails with a code when you ask it to.
- [Add your own payment gateway](https://spirket.github.io/laravel-pardakht/custom/index.md): A gateway of your own gets the locks, logs, events, and statuses of the package.
- [Settings of Laravel Pardakht](https://spirket.github.io/laravel-pardakht/settings/index.md): Every variable of the package and what it is unless you set it.
- [Before you go live with a gateway](https://spirket.github.io/laravel-pardakht/live/index.md): Six things to do with a new gateway, such as a small payment with a real card.
