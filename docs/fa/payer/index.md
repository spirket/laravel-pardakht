# بررسی پرداخت‌کننده: کد ملی، موبایل و کارت‌های مجاز

بدانید پول از کارت خود مشتری آمده است یا نه، در درگاه‌هایی که می‌توانند آن را بررسی کنند.

کیف پول، صرافی یا شرکت وام‌دهنده باید بداند که پول از حساب خود مشتری آمده است. برای این بررسی، یک `payer` به سفارش بدهید و هر چه از مشتری می‌دانید در آن بنویسید: کد ملی، شماره‌ی موبایل یا کارت‌هایی که اجازه‌ی پرداخت دارند:


```go
payment, err := pardakht.Start(ctx, pardakht.Order{
	// ...
	Payer: pardakht.Payer{
		NationalCode: "0012345679",
		Mobile:       "09121234567",
		Cards:        []string{"6037991234561234"},
	},
})
```

```rust
let payment = start(laravel_pardakht::Order {
    // ...
    payer: Payer {
        national_code: "0012345679".into(),
        mobile: "09121234567".into(),
        cards: vec!["6037991234561234".into()],
    },
    ..Default::default()
})
.await?;
```

```php
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Payer;
use Negahi\Pardakht\Order as PaymentOrder;

$payment = Pardakht::start(new PaymentOrder(
    // ...
    payer: new Payer(
        nationalCode: '0012345679',
        mobile: '09121234567',
        cards: ['6037991234561234'],
    ),
));
```


فیلد `customer` در سفارش چیز دیگری است و درگاه فقط برای پر کردن صفحه‌ی خود از آن استفاده می‌کند.

## بررسی‌های هر درگاه

| درگاه | کد ملی | موبایل | کارت‌ها | هش کارت |
| --- | --- | --- | --- | --- |
| `zibal` | ✓ | ✓ | ✓ هر تعداد کارت | — |
| `vandar` | ✓ همراه موبایل | — | ✓ تا ۱۰ کارت | ✓ |
| `jibit` | با تنظیم | — | با تنظیم | فقط تایید |
| `pasargad` | با تنظیم | با تنظیم | ✓ یک کارت | ✓ |
| `irankish` | با تنظیم | — | — | — |
| `zarinpal` | — | — | ✓ یک کارت | ✓ |
| `nextpay` | — | — | ✓ یک کارت | — |
| `aqayepardakht` | — | — | ✓ یک کارت | — |
| `novinopay` | — | — | ✓ یک کارت | — |
| `payping` | — | — | — | فقط تایید |
| `saman` | — | — | — | فقط تایید |

درگاه‌هایی که در این جدول نیستند چیزی را بررسی نمی‌کنند. اگر درگاه فقط یک کارت بپذیرد و شما چند کارت مجاز داشته باشید، پکیج هنگام تایید خودش کارت را مقایسه می‌کند.

- **هش کارت** مقدار SHA-256 شماره‌ی کارت است که پکیج آن را با کارت‌های مجاز مقایسه می‌کند. **فقط تایید** یعنی هش یکسان درست بودن کارت را ثابت می‌کند، اما هش متفاوت چیزی را ثابت نمی‌کند، چون درگاه روش ساخت آن را مستند نکرده است.
- **همراه موبایل** یعنی وندار کد ملی را فقط در صورتی بررسی می‌کند که شماره‌ی موبایل را هم داده باشید.
- **با تنظیم** یعنی درگاه این مورد را فقط پس از فعال کردن آن برای حساب شما بررسی می‌کند. ابتدا از درگاه بخواهید و سپس `JIBIT_PAYER_CHECKS`، `PASARGAD_PAYER_CHECKS` یا `IRANKISH_PAYER_CHECKS` را تنظیم کنید، مثلاً `national_code,cards`.

برای نمایش درگاه‌هایی که می‌توانند پرداخت‌کننده را بررسی کنند، از هر درگاه بپرسید چه چیزی را بررسی می‌کند:


```go
for _, gateway := range pardakht.Available(ctx, amount) {
	if len(gateway.Enforces(payer)) > 0 {
		// درگاه این مشخصات پرداخت‌کننده را بررسی می‌کند.
	}
}
```

```rust
for gateway in available(amount).await? {
    if !gateway.enforces(&payer).is_empty() {
        // درگاه این مشخصات پرداخت‌کننده را بررسی می‌کند.
    }
}
```

```php
foreach (Pardakht::available($amount) as $gateway) {
    if ($gateway->enforces($payer) !== []) {
        // درگاه این مشخصات پرداخت‌کننده را بررسی می‌کند.
    }
}
```


## خواندن نتیجه

پس از تایید پرداخت، نتیجه در `payer_matched` است:


```go
payment, err := pardakht.Verify(ctx, payment, pardakht.Callback(r))
switch payment.PayerMatched {
case pardakht.PayerYes: // خود پرداخت‌کننده پول داده است
case pardakht.PayerNo: // پرداخت با کارت دیگر: پول را برگردانید
case pardakht.PayerUnknown: // قابل تشخیص نیست
}
```

```rust
let payment = verify(&payment, Callback::from(&request)).await?;
match payment.payer_matched {
    Some(PayerMatch::Yes) => {}     // خود پرداخت‌کننده پول داده است
    Some(PayerMatch::No) => {}      // پرداخت با کارت دیگر: پول را برگردانید
    Some(PayerMatch::Unknown) => {} // قابل تشخیص نیست
    None => {}                      // سفارش پرداخت‌کننده نداشت
}
```

```php
$payment = Pardakht::verify($payment, $request);
match ($payment->payerMatched) {
    PayerMatch::Yes => null,     // خود پرداخت‌کننده پول داده است
    PayerMatch::No => null,      // پرداخت با کارت دیگر: پول را برگردانید
    PayerMatch::Unknown => null, // قابل تشخیص نیست
    null => null,                // سفارش پرداخت‌کننده نداشت
};
```


| `payer_matched` | معنی |
| --- | --- |
| `yes` | درگاه پرداخت‌کننده را بررسی کرده یا هش کارت با یکی از کارت‌های مجاز یکسان است |
| `no` | پرداخت با کارت دیگری انجام شده است |
| `unknown` | درگاه چیزی از پرداخت‌کننده را بررسی نمی‌کند و رقم‌های نمایان کارت هم با کارت‌های مجاز تناقضی ندارند |

> [!WARNING]
> پرداختی که نتیجه‌ی آن `no` است همچنان پرداخت شده و پول نزد شماست. سفارش را تحویل ندهید و پول را با `reverse` یا `refund` برگردانید.

- نتیجه‌ی `yes` فقط به موارد `payer.enforced` مربوط است. اگر فقط `card` یا `cards` در آن باشد، کد ملی بررسی نشده است.
- اگر درگاه پیش از برداشت پول تشخیص دهد که کارت متعلق به شخص دیگری است، خطای `payer_mismatch` می‌گیرید و وضعیت پرداخت `failed` می‌شود.
- پرداخت هیچ‌وقت کد ملی یا شماره‌ی کامل کارت را نگه نمی‌دارد. مقدار SHA-256 کارت‌های مجاز و رقم‌های اول و آخر آن‌ها را نگه می‌دارد که از روی این دو می‌توان شماره‌ی کارت را محاسبه کرد. هیچ‌وقت کل پرداخت را به مرورگر نفرستید.

