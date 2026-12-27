# Changelog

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
