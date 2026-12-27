# استعلام کارت، شبا و شاهکار در لاراول با وندار، جیبیت و نکست‌پی

بپرسید یک کارت، شبا یا کد ملی مال کیست، و دو تا از آن‌ها مال یک نفر هستند یا نه.

وندار، جیبیت و نکست‌پی می‌گویند یک کارت یا شبا مال کیست، و چیزی که یک نفر به شما داده مال خودش است یا نه. وندار و جیبیت اتباع خارجی و شرکت‌ها را هم می‌شناسند. همه برای هر استعلام کارمزد می‌گیرند، پس جواب را نگه دارید.

## روشن کردن


```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```


این تنظیمات از تنظیمات پرداخت جدا هستند و می‌توانید فقط یکی را داشته باشید. شرکتی که تنظیمات پرداخت ندارد در صفحه‌ی انتخاب درگاه نمی‌آید و هیچ‌وقت درگاه پیش‌فرض نمی‌شود. قبل از استفاده، بخش [refresh token وندار](../gateways/#facilitators) را بخوانید.

## پرسیدن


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


تاریخ‌ها شمسی‌اند. فاصله، خط تیره و اسلش در کارت، شبا و تاریخ اشکالی ندارد.

- **عکس‌ها** به شکل data URL می‌آیند و `<img>` همان را نشان می‌دهد. عکسی که ثبت احوال ندارد خالی است، و اگر هیچ عکسی نباشد خطا `not_found` است.
- **صاحبان امضا** متن ثبتی را دارد که می‌گوید امضای چه کسانی شرکت را متعهد می‌کند، و اعضای هیئت مدیره را. دوره‌ی یک عضو ممکن است تمام شده باشد، پس تاریخ پایان را نگاه کنید.
- تاریخ‌های پاسخ اتباع و شرکت‌ها همان‌طور است که شرکت می‌نویسد. تاریخ‌های وندار برای اتباع و هیئت مدیره میلادی است.

## هر کدام چه دارد

| | وندار | جیبیت | نکست‌پی |
| --- | --- | --- | --- |
| حساب یک کارت | دارد، با دو کارمزد | دارد | دارد، شبا و اسم |
| حساب یک شبا | دارد | دارد | ندارد |
| کد ملی و موبایل (شاهکار) | دارد | دارد | دارد |
| کد ملی و شبا | دارد | دارد، با تاریخ تولد هم | ندارد |
| کد ملی و کارت | ندارد | دارد، با تاریخ تولد هم | ندارد |
| موبایل و کارت | دارد | ندارد | ندارد |
| اسم و کارت یا شبا | ندارد | دارد | ندارد |
| کد ملی، تاریخ تولد و اسم | دارد | دارد | ندارد |
| مشخصات صاحب کد ملی و تاریخ تولد | دارد | دارد | دارد |
| آدرس یک کد پستی | دارد | دارد | ندارد |
| عکس کارت ملی و شناسنامه | دارد | ندارد | ندارد |
| مشخصات صاحب کد فیدا (اتباع خارجی) | دارد | دارد | ندارد |
| مشخصات شرکت از روی شناسه ملی | دارد | دارد | ندارد |
| صاحبان امضا و هیئت مدیره‌ی شرکت | دارد، بدون کد ملی اعضا | دارد، با دو کارمزد بیشتر | ندارد |
| شرکت و موبایل یا شبا | ندارد | دارد | ندارد |

عکس، اتباع، شرکت و صاحبان امضا از روی مستندات وندار و جیبیت نوشته شده‌اند و با حساب واقعی امتحانشان نکرده‌ایم.

نکست‌پی پاسخ کامل را فقط برای مشخصات صاحب کد ملی مستند کرده است. فیلدهای پاسخ کارت و شاهکار را از یک پکیج متن‌باز دیگر گرفته‌ایم، پس اول این دو را امتحان کنید. نکست‌پی استعلام شبا هم دارد، ولی فیلدهای پاسخش را نمی‌دانیم.

ترکیبی که شرکت ندارد خطای `unsupported` می‌دهد. اسم‌ها از ۸۰ درصد شباهت به بالا یکی حساب می‌شوند، و `similarity` خود عدد را دارد تا خودتان هم بتوانید تصمیم بگیرید.

## وقتی چیزی پیدا نشود

شماره‌ای که شرکت آن را نمی‌شناسد خطای `not_found` می‌دهد. دو چیزی که مال یک نفر نیستند خطا نیستند: `matched` برابر false است. اگر حساب شما نزد شرکت پول کافی نداشته باشد خطا `insufficient_balance` است. خطای استعلام وضعیت ندارد، چون پرداختی در کار نیست.

چیزی که می‌پرسید و جوابی که می‌گیرید هویت یک نفر را نشان می‌دهد، پس هیچ‌کدام در لاگ نمی‌آید. رویداد هم ندارد.

