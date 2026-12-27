# Card, IBAN, and Shahkar inquiries in Laravel with Vandar, Jibit, and NextPay

Ask whose a card, an IBAN, or a national code is, and whether two of them belong together.

Vandar, Jibit, and NextPay can tell whose a card or an IBAN is, and whether what a person gave you belongs to them. All of them take a fee for each inquiry, so keep the answer.

## Turn it on

```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```

These are apart from the payment settings, and you can have only one of them. A company without settings for payments isn't on the checkout page and is never the default gateway. Read about [Vandar's refresh token](../gateways/#facilitators) before you use it.

## Ask

```go
account, err := pardakht.AccountOf(ctx, "jibit", "6037991234567890") // a card or an IBAN
fmt.Println(account.IBAN, account.BankCode, account.Owners)

matching, err := pardakht.Match(ctx, "vandar", pardakht.Person{NationalCode: "0012345678", Mobile: "09121234567"})
fmt.Println(matching.Matched)

identity, err := pardakht.IdentityOf(ctx, "vandar", "0012345678", "1370-01-31")
address, err := pardakht.AddressOf(ctx, "jibit", "1234567890")
```

```rust
let account = account_of("jibit", "6037991234567890").await?; // a card or an IBAN
println!("{} {} {:?}", account.iban, account.bank_code, account.owners);

let person = Person {
    national_code: "0012345678".into(),
    mobile: "09121234567".into(),
    ..Default::default()
};
println!("{}", match_person("vandar", person).await?.matched);

let identity = identity_of("vandar", "0012345678", "1370-01-31").await?;
let address = address_of("jibit", "1234567890").await?;
```

```php
$account = Pardakht::accountOf('jibit', '6037991234567890'); // a card or an IBAN
echo $account->iban, $account->bankCode, implode(', ', $account->owners);

$matching = Pardakht::match('vandar', new Person(nationalCode: '0012345678', mobile: '09121234567'));
echo $matching->matched ? 'yes' : 'no';

$identity = Pardakht::identityOf('vandar', '0012345678', '1370-01-31');
$address = Pardakht::addressOf('jibit', '1234567890');
```

Dates are in the Iranian calendar. Spaces, dashes, and slashes in cards, IBANs, and dates are fine.

## What each one has

| | Vandar | Jibit | NextPay |
| --- | --- | --- | --- |
| The account of a card | Yes, with two fees | Yes | Yes, the IBAN and the name |
| The account of an IBAN | Yes | Yes | No |
| National code and mobile number (Shahkar) | Yes | Yes | Yes |
| National code and IBAN | Yes | Yes, also with a birth date | No |
| National code and card | No | Yes, also with a birth date | No |
| Mobile number and card | Yes | No | No |
| Name and a card or an IBAN | No | Yes | No |
| National code, birth date, and name | Yes | Yes | No |
| Who has a national code and a birth date | Yes | Yes | Yes |
| The address of a postal code | Yes | Yes | No |

NextPay documents the whole answer only for who has a national code. The fields of the card and of Shahkar come from another open package, so try these two first. It has an inquiry for an IBAN too, but we don't know the fields of its answer.

A pair that the company doesn't have fails with `unsupported`. Names match from a similarity of 80 percent, and `similarity` has the number, so you can decide for yourself.

## When it finds nothing

A number that the company doesn't know is the error `not_found`. Two things that don't belong together are no error: `matched` is false. An empty account at the company is `insufficient_balance`. The error of an inquiry has no status, because no payment has a part in it.

What you asked and what came back tell who a person is, so neither is ever in the log. There is no event either.

