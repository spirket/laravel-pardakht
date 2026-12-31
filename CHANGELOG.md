# Changelog

## 1.0.0

The first stable version. From now on, only a new major version can break your code. Your code needs no change.

These fixes are for answers that gateways rarely give:

- **A payment that may be paid is never `failed`:** when a verify had no amount, or another amount on a payment that the gateway had already taken, the status was `failed` for some gateways. It is `unknown` now, so your application asks again and doesn't tell the customer that the money didn't move.
- **Bajet:** a final status that its guide doesn't have is `unknown_error` now, and not `not_paid`.
- **TorobPay and Zibal:** the status of a refund is `unknown` when the answer doesn't say it.
- **Vandar:** a page for 404 that isn't Vandar's own answer is no longer taken as "not found".
- **Go and Rust:** an amount that the gateway writes as `100.0` or `2.5E7` is read, as in PHP.
- **Go and Rust:** a gateway's redirect isn't followed any more, because the request, with its keys, would go to another address.

## 0.9.3

**Update from 0.9.2 if you use laravel-card-to-card, or a gateway of your own without an address:** 0.9.2 refused to start a payment when the gateway gave no `redirect_url`, with `unknown_error`. That is right for a bank, but not for a payment that your application shows in its own page. Now only the token is needed. Nothing else changed.

## 0.9.2

- **Refunds and payouts are sent once:** when two requests sent a refund with the same ID, or a job ran again after a lost answer, the money could go back twice, because most gateways don't get your ID. Now the second one gets the answer of the first. If that answer was lost, it gets `unknown_result`, and nothing is sent until `RefundStatus` says that the refund failed or didn't arrive. The same ID with another amount is `duplicate_order`. The same is true for payouts.
- **Answers that aren't answers:** a web page with the status 200, such as a page for maintenance, was taken as a success in some operations of Jibit, PayPing, Vandar, AsanPardakht, and Etebarino. It is `unknown` now. A start without a token fails with `unknown_error`.
- **Stored payments don't go back:** a slow answer or a second start with the same ID could put `pending` over a payment that was `paid`, or empty its token.
- **The store can't break your transaction:** on PostgreSQL, a row that couldn't be stored made the transaction of your application fail. A tracking code of more than 255 characters is cut, and the event is stored even when the payment can't be.
- **Large tables:** new indexes for the payments that wait for a verify, and for deleting old events. With a million payments, the first query took from 0.2 to 0.7 seconds, and takes less than a millisecond with the index.
- **PHP:** the log also hides the secrets in lists, such as several cards in one field.
- **Guide:** how to [find the open payments](https://github.com/spirket/laravel-pardakht#finding-open-payments) and [delete old events](https://github.com/spirket/laravel-pardakht#deleting-old-events), the sum of several refunds, and a cache for each tenant.

When you upgrade:

- With `PARDAKHT_STORE=true`, publish the migrations again and run `migrate`. The file that you have isn't changed, and the new one adds the indexes. In Go, add its line to `All`. If your tables have millions of rows, run it at a quiet hour, because PostgreSQL blocks writes until an index is ready. The package also works without it.
- If your code sends several refunds of one payment with the same ID, give each its own ID.
- After `unknown`, ask for the status of a refund. Sending it again with the same ID doesn't reach the gateway any more.
- A payout that another request is sending is `in_progress` and keeps its status. It was `failed` before.

## 0.9.1

- **Go:** the text of a lost connection is masked in the log too, as in Rust and PHP, so a card or mobile number in the address of a gateway can't be there. The bodies of requests are masked only when `LogBodies` is on, because nothing else needs them.

## 0.9.0

- **Who must pay:** an order takes a `payer` with a national code, a mobile number, and the cards that may pay, and each gateway gets them in its own fields. The gateway's info has `payer_checks` and `Enforces`, which tell what it really enforces. After verify, the payment has `card_hash` and `payer_matched`: `yes`, `no`, or `unknown`. A gateway that refuses another person's card fails with the new code `payer_mismatch`.
- **Accounts from the application:** `GatewaysUsing` in Go, `gateways_using` in Rust, and `Pardakht::gatewaysUsing()` in PHP take a function that returns the accounts, with a driver, settings, whether each is active, a priority, and a limit for one payment. It is called in each operation and nothing of it is kept, so a change works at once. The settings are used when it returns none.
- **Nothing is loaded by itself:** the package doesn't run its migration any more. Copy it with `vendor:publish --tag=pardakht-migrations` in PHP, and with `pardakht:publish migrations` in Go and Rust.
- **SPA:** `redirect_url` and `redirect_fields` are documented as a part of the stable API, and `redirect` is only a help.

When you upgrade:

- With `PARDAKHT_STORE=true`, publish the migration. It has the name that it had, so a database with the two tables doesn't make them again.
- Without `PARDAKHT_GATEWAY`, an order that names no gateway goes to the first one that takes its amount, and no longer always to the first one.
- **Go:** the interface `Payer`, of a gateway with payouts, is `PayoutSender` now, because `Payer` is who pays.
- A gateway of your own reads the mobile number from `order.Mobile()` in Go, and `order.mobile()` in Rust and PHP, which also has the payer's.

## 0.8.0

- **Mellat:** refund of all or a part of a settled payment, and the status of a refund, in all three languages. It follows the guides of the bank itself.
- **IranKish:** the status of a payment. It also finds a payment whose customer never came back, and brings what verify needs, so a job can verify it without the callback.
- **Guide:** Mellat reverses up to 3 hours after verify, and what the refunds of Sadad and Parsian wait for.

## 0.7.0

- **PHP:** a model can cast a JSON column to what the package returns, such as `'payment' => Payment::class`, and gives you the same object back. It works for `Payment`, `Refund`, `Payout`, and the answers of all inquiries, which now have `fromArray()` too. A column that you cast to `array` keeps working, and its data needs no change.
- **PHP:** `Info`, which `gateways()` and `available()` return, has `toArray()`. Its JSON has `min` and `max` as numbers in rials now, as in Go and Rust, and no longer as objects.
- **Rust:** the answers of the inquiries can be read back from JSON.
- **Guide:** a box with the `.env` lines of each gateway, and how to save a payment in the database.

## 0.6.0

- **Zarinpal:** refund of all or a part of a payment, in all three languages, with `ZARINPAL_ACCESS_TOKEN` and `ZARINPAL_TERMINAL_ID`. It follows Zarinpal's own SDKs.
- **Inquiries of Vandar and Jibit:** who has a FIDA code (foreigners), the company of a national ID, and who signs for a company. Vandar also has the photos of the national card and the birth certificate, and Jibit also compares a company with a mobile number or an IBAN.
- **Mellat:** the status of a payment, from a guide of the bank itself.

The log hides what these inquiries ask and answer. A PHP application that published `config/pardakht.php` adds the new settings there too.

## 0.5.0

More of what NextPay and Aqaye Pardakht offer, in all three languages:

- **NextPay:** payouts to an IBAN, their status, and the balance, with `NEXTPAY_WID` and `NEXTPAY_AUTH`. Inquiries of the account of a card, of a national code with a mobile number (Shahkar), and of who has a national code, with `NEXTPAY_INQUIRY_API`.
- **Aqaye Pardakht:** the status of a payment, payouts to the IBANs of its panel, their status, and the balance, with `AQAYEPARDAKHT_ACCOUNT` and `AQAYEPARDAKHT_CODE`.

The log hides the secrets of these services. A PHP application that published `config/pardakht.php` adds the new settings there too.

## 0.4.0

We read the site and the documentation of each gateway, and added what they offer:

- Refund and its status at Zibal, and refund at Shepa.
- Reverse at IranKish and Sepehr.
- Status at Pasargad, PayPing, ParsPal, IranDargah, and Sepordeh.
- About 100 more bank codes.

The guide's table of gateways now also tells what a gateway has and the package doesn't call.

Fixed:

- **AsanPardakht:** a verified payment is reversed with the bank's `Cancel`, because its `Reverse` works only before verify. Settle no longer takes a payment that was reversed for a settled one, and takes a second settle for done. If you use AsanPardakht, update.
- **Pasargad:** reverse sends the verify that the bank asks for first. The code `13383` no longer means that a payment was confirmed.
- **Sepordeh** has its new address, and a sandbox.

Changed, and you must do something:

- **IranDargah** uses the second version of its API. Make a token in its panel, and put it in `IRANDARGAH_TOKEN` in place of `IRANDARGAH_MERCHANT_ID`. In code, the field is `Token` or `token`. A payment that started before the update may fail to verify after it, so update when none is open. A PHP application that published `config/pardakht.php` changes `merchant_id` to `token` there too.

## 0.3.0

The other services of Vandar and Jibit, in all three languages:

- Inquiries: the account and the owner of a card or an IBAN, whether a national code, a mobile number, a card, an IBAN, or a name belong together, who has a national code, and the address of a postal code.
- Payouts to an IBAN, their status, taking one back (Vandar), and the balance.
- Refunds at Vandar.

There are two new codes, `not_found` and `insufficient_balance`, and a new event for payouts. A gateway with settings only for these services has the kind `services`, and is never on the checkout page.

Changed for the gateways that were there:

- Requests that need a new access token at the same time wait for one login.
- A refund whose id the gateway has already seen is `unknown` and not `failed`, because the first one may have gone through.
- The log hides the middle of IBANs, and more fields that tell who a person is.

## 0.2.0

19 new gateways, in all three languages:

- Buy now, pay later: SnappPay, Azki Vam, Tara, Bajet, Vibe, and Etebarino.
- Banks: Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, and Sepehr.
- Facilitators: BitPay, Shepa, ParsPal, IranDargah, Payfa, and Sepordeh.

They follow the code of other open packages, because their documentation isn't public. The guide tells which gateway comes from where.

For a gateway of your own: calls to SOAP services, the raw text of an answer, and numbers for the banks that take no other order id.

## 0.1.2

Rust: works with Laravel Rust 0.7. Go and PHP are the same as 0.1.1.

## 0.1.1

PHP: works with Guzzle 8, which new Laravel applications have. Go and Rust are the same as 0.1.0.

## 0.1.0

The first version, for Laravel Go, Laravel Rust, and Laravel for PHP.
