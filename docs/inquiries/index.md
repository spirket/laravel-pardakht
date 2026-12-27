# Card, IBAN, and Shahkar inquiries with Vandar, Jibit, and NextPay

Find out who owns a card, an IBAN, or a national code, and whether two of them belong to one person.

Vandar, Jibit, and NextPay can tell you who owns a card or an IBAN, and whether two pieces of information belong to the same person. Vandar and Jibit also cover foreigners and companies. Each inquiry has a fee, so save the answer.

## Configuring inquiries

```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```

These settings are separate from the settings for payments, and you may have only one of the two. A company that you use only for inquiries isn't on the checkout page and is never the default gateway. Before you use Vandar, read about its [refresh token](../gateways/#facilitators).

## Making an inquiry

```go
account, err := pardakht.AccountOf(ctx, "jibit", "6037991234567890") // a card or an IBAN
fmt.Println(account.IBAN, account.BankCode, account.Owners)

matching, err := pardakht.Match(ctx, "vandar", pardakht.Person{NationalCode: "0012345678", Mobile: "09121234567"})
fmt.Println(matching.Matched)

identity, err := pardakht.IdentityOf(ctx, "vandar", "0012345678", "1370-01-31")
address, err := pardakht.AddressOf(ctx, "jibit", "1234567890")
photos, err := pardakht.PhotosOf(ctx, "vandar", "0012345678", "1370-01-31")
foreigner, err := pardakht.ForeignerOf(ctx, "vandar", "0111111111") // the FIDA code

company, err := pardakht.CompanyOf(ctx, "jibit", "10101234567") // the national ID, with 11 digits
signers, err := pardakht.SignersOf(ctx, "jibit", "10101234567")
fmt.Println(company.Name, signers.Rule, signers.Members)

matching, err = pardakht.Match(ctx, "jibit", pardakht.Person{CompanyID: "10101234567", IBAN: "IR040620000000203505282003"})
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
let photos = photos_of("vandar", "0012345678", "1370-01-31").await?;
let foreigner = foreigner_of("vandar", "0111111111").await?; // the FIDA code

let company = company_of("jibit", "10101234567").await?; // the national ID, with 11 digits
let signers = signers_of("jibit", "10101234567").await?;
println!("{} {} {:?}", company.name, signers.rule, signers.members);

let person = Person {
    company_id: "10101234567".into(),
    iban: "IR040620000000203505282003".into(),
    ..Default::default()
};
let matching = match_person("jibit", person).await?;
```

```php
$account = Pardakht::accountOf('jibit', '6037991234567890'); // a card or an IBAN
echo $account->iban, $account->bankCode, implode(', ', $account->owners);

$matching = Pardakht::match('vandar', new Person(nationalCode: '0012345678', mobile: '09121234567'));
echo $matching->matched ? 'yes' : 'no';

$identity = Pardakht::identityOf('vandar', '0012345678', '1370-01-31');
$address = Pardakht::addressOf('jibit', '1234567890');
$photos = Pardakht::photosOf('vandar', '0012345678', '1370-01-31');
$foreigner = Pardakht::foreignerOf('vandar', '0111111111'); // the FIDA code

$company = Pardakht::companyOf('jibit', '10101234567'); // the national ID, with 11 digits
$signers = Pardakht::signersOf('jibit', '10101234567');
echo $company->name, $signers->rule, $signers->members[0]->name;

$matching = Pardakht::match('jibit', new Person(companyId: '10101234567', iban: 'IR040620000000203505282003'));
```

Dates are in the Jalali calendar. You may write cards, IBANs, and dates with spaces, dashes, or slashes.

- **Photos** are data URLs that you can use in an `<img>`. A photo that the registry doesn't have is empty. If there are none, you get `not_found`.
- **Signers** have the registry's text about whose signatures bind the company, and the members of the board. A membership may have expired, so check its end date.
- **Dates of foreigners and companies** are in the format of the provider. Vandar's dates of foreigners and board members are Gregorian.

## Supported inquiries

| Inquiry | Vandar | Jibit | NextPay |
| --- | --- | --- | --- |
| The account of a card | Yes, with two fees | Yes | Yes, the IBAN and the name |
| The account of an IBAN | Yes | Yes | No |
| National code and mobile number (Shahkar) | Yes | Yes | Yes |
| National code and IBAN | Yes | Yes, also with a birth date | No |
| National code and card | No | Yes, also with a birth date | No |
| Mobile number and card | Yes | No | No |
| Name and a card or an IBAN | No | Yes | No |
| National code, birth date, and name | Yes | Yes | No |
| The person of a national code and a birth date | Yes | Yes | Yes |
| The address of a postal code | Yes | Yes | No |
| The photos of the national card and the birth certificate | Yes | No | No |
| The person of a FIDA code (foreigners) | Yes | Yes | No |
| The company of a national ID (11 digits) | Yes | Yes | No |
| The signers and the board of a company | Yes, without their national codes | Yes, with two more fees | No |
| A company and a mobile number or an IBAN | No | Yes | No |

NextPay fully documents only the answer about the owner of a national code. The fields of its card and Shahkar answers come from an open package. It also has an IBAN inquiry whose answer isn't documented, so the package doesn't support it.

An inquiry that the provider doesn't have fails with `unsupported`. Names match from a similarity of 80 percent, and you may read the number in `similarity`.

## Handling the result

- A number that the provider doesn't know gives the error `not_found`.
- Two values that don't belong together aren't an error: `matched` is false.
- If your account at the provider is empty, you get `insufficient_balance`.

The error of an inquiry has no payment status. The questions and the answers identify a person, so they are never in the log and dispatch no event.

