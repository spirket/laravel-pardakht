# استعلام کارت، شبا و شاهکار با وندار، جیبیت و نکست‌پی

صاحب یک کارت، شبا یا کد ملی را مشخص کنید و ببینید دو مشخصه متعلق به یک نفر است یا نه.

وندار، جیبیت و نکست‌پی می‌توانند صاحب کارت یا شبا را مشخص کنند و بگویند دو مشخصه متعلق به یک نفر است یا نه. وندار و جیبیت استعلام اتباع خارجی و شرکت‌ها را هم دارند. هر استعلام کارمزد دارد، بنابراین پاسخ آن را ذخیره کنید.

## تنظیم استعلام


```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```


این تنظیمات از تنظیمات پرداخت جدا هستند و می‌توانید فقط یکی از آن‌ها را داشته باشید. شرکتی که فقط برای استعلام از آن استفاده می‌کنید در صفحه‌ی انتخاب درگاه نمی‌آید و هیچ‌وقت درگاه پیش‌فرض نمی‌شود. پیش از استفاده از وندار، بخش [refresh token](../gateways/#facilitators) آن را بخوانید.

## انجام استعلام


```go
account, err := pardakht.AccountOf(ctx, "jibit", "6037991234567890") // کارت یا شبا
fmt.Println(account.IBAN, account.BankCode, account.Owners)

matching, err := pardakht.Match(ctx, "vandar", pardakht.Person{NationalCode: "0012345678", Mobile: "09121234567"})
fmt.Println(matching.Matched)

identity, err := pardakht.IdentityOf(ctx, "vandar", "0012345678", "1370-01-31")
address, err := pardakht.AddressOf(ctx, "jibit", "1234567890")
photos, err := pardakht.PhotosOf(ctx, "vandar", "0012345678", "1370-01-31")
foreigner, err := pardakht.ForeignerOf(ctx, "vandar", "0111111111") // کد فیدا

company, err := pardakht.CompanyOf(ctx, "jibit", "10101234567") // شناسه‌ی ملی، با 11 رقم
signers, err := pardakht.SignersOf(ctx, "jibit", "10101234567")
fmt.Println(company.Name, signers.Rule, signers.Members)

matching, err = pardakht.Match(ctx, "jibit", pardakht.Person{CompanyID: "10101234567", IBAN: "IR040620000000203505282003"})
```

```rust
let account = account_of("jibit", "6037991234567890").await?; // کارت یا شبا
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
let foreigner = foreigner_of("vandar", "0111111111").await?; // کد فیدا

let company = company_of("jibit", "10101234567").await?; // شناسه‌ی ملی، با 11 رقم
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
$account = Pardakht::accountOf('jibit', '6037991234567890'); // کارت یا شبا
echo $account->iban, $account->bankCode, implode(', ', $account->owners);

$matching = Pardakht::match('vandar', new Person(nationalCode: '0012345678', mobile: '09121234567'));
echo $matching->matched ? 'yes' : 'no';

$identity = Pardakht::identityOf('vandar', '0012345678', '1370-01-31');
$address = Pardakht::addressOf('jibit', '1234567890');
$photos = Pardakht::photosOf('vandar', '0012345678', '1370-01-31');
$foreigner = Pardakht::foreignerOf('vandar', '0111111111'); // کد فیدا

$company = Pardakht::companyOf('jibit', '10101234567'); // شناسه‌ی ملی، با 11 رقم
$signers = Pardakht::signersOf('jibit', '10101234567');
echo $company->name, $signers->rule, $signers->members[0]->name;

$matching = Pardakht::match('jibit', new Person(companyId: '10101234567', iban: 'IR040620000000203505282003'));
```


تاریخ‌ها شمسی هستند. کارت، شبا و تاریخ را می‌توانید با فاصله، خط تیره یا اسلش بنویسید.

- **عکس‌ها** به شکل data URL هستند و می‌توانید آن‌ها را در `<img>` بگذارید. عکسی که در ثبت احوال نباشد خالی است. اگر هیچ عکسی نباشد، `not_found` می‌گیرید.
- **صاحبان امضا** شامل متن ثبت شرکت‌ها درباره‌ی امضاهای تعهدآور و اعضای هیئت مدیره است. ممکن است دوره‌ی یک عضو تمام شده باشد، پس تاریخ پایان آن را بررسی کنید.
- **تاریخ‌های اتباع خارجی و شرکت‌ها** با قالب خود ارائه‌دهنده برمی‌گردند. در وندار، تاریخ‌های اتباع خارجی و اعضای هیئت مدیره میلادی هستند.

## استعلام‌های پشتیبانی‌شده

| استعلام | وندار | جیبیت | نکست‌پی |
| --- | --- | --- | --- |
| حساب یک کارت | دارد، با دو کارمزد | دارد | دارد، شبا و نام |
| حساب یک شبا | دارد | دارد | ندارد |
| کد ملی و موبایل (شاهکار) | دارد | دارد | دارد |
| کد ملی و شبا | دارد | دارد، با تاریخ تولد هم | ندارد |
| کد ملی و کارت | ندارد | دارد، با تاریخ تولد هم | ندارد |
| موبایل و کارت | دارد | ندارد | ندارد |
| نام و کارت یا شبا | ندارد | دارد | ندارد |
| کد ملی، تاریخ تولد و نام | دارد | دارد | ندارد |
| مشخصات صاحب کد ملی و تاریخ تولد | دارد | دارد | دارد |
| آدرس یک کد پستی | دارد | دارد | ندارد |
| تصویر کارت ملی و شناسنامه | دارد | ندارد | ندارد |
| مشخصات صاحب کد فیدا (اتباع خارجی) | دارد | دارد | ندارد |
| مشخصات شرکت از روی شناسه‌ی ملی | دارد | دارد | ندارد |
| صاحبان امضا و هیئت مدیره‌ی شرکت | دارد، بدون کد ملی اعضا | دارد، با دو کارمزد بیشتر | ندارد |
| شرکت و موبایل یا شبا | ندارد | دارد | ندارد |

نکست‌پی فقط پاسخ مشخصات صاحب کد ملی را کامل مستند کرده است. فیلدهای پاسخ کارت و شاهکار آن از یک پکیج متن‌باز آمده‌اند. استعلام شبا هم دارد، اما پاسخ آن مستند نیست و پکیج از آن پشتیبانی نمی‌کند.

استعلامی که ارائه‌دهنده ندارد خطای `unsupported` می‌دهد. نام‌ها از شباهت ۸۰ درصد به بالا یکسان حساب می‌شوند و عدد آن در `similarity` است.

## بررسی نتیجه

- اگر ارائه‌دهنده شماره را نشناسد، خطای `not_found` می‌گیرید.
- اگر دو مقدار به هم تعلق نداشته باشند، خطایی رخ نمی‌دهد و `matched` برابر false است.
- اگر حساب شما نزد ارائه‌دهنده موجودی نداشته باشد، `insufficient_balance` می‌گیرید.

خطای استعلام وضعیت پرداخت ندارد. پرسش‌ها و پاسخ‌ها هویت افراد را مشخص می‌کنند، بنابراین هیچ‌وقت در لاگ نمی‌آیند و ایونتی هم ندارند.

