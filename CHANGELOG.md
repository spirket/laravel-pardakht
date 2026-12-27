# Changelog

## 0.8.0

- **Mellat:** refund of all or a part of a settled payment, and the status of a refund, in all three languages. It follows the guides of the bank itself, and we haven't tried it with a real account.
- **IranKish:** the status of a payment. It also finds a payment whose customer never came back, and brings what verify needs, so a job can verify it without the callback.
- **Guide:** Mellat reverses up to 3 hours after verify, and what the refunds of Sadad and Parsian wait for.

## 0.7.0

- **PHP:** a model can cast a JSON column to what the package returns, such as `'payment' => Payment::class`, and gives you the same object back. It works for `Payment`, `Refund`, `Payout`, and the answers of all inquiries, which now have `fromArray()` too. A column that you cast to `array` keeps working, and its data needs no change.
- **PHP:** `Info`, which `gateways()` and `available()` return, has `toArray()`. Its JSON has `min` and `max` as numbers in rials now, as in Go and Rust, and no longer as objects.
- **Rust:** the answers of the inquiries can be read back from JSON.
- **Guide:** a box with the `.env` lines of each gateway, and how to save a payment in the database.

## 0.6.0

- **Zarinpal:** refund of all or a part of a payment, in all three languages, with `ZARINPAL_ACCESS_TOKEN` and `ZARINPAL_TERMINAL_ID`. It follows Zarinpal's own SDKs, and we haven't tried it with a real account.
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
