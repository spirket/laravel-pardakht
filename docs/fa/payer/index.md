# مطمئن شدن از پرداخت‌کننده: کد ملی، موبایل و کارت‌های مجاز

به سفارش یک پرداخت‌کننده بدهید، ببینید کدام درگاه آن را اجرا می‌کند، و از تأیید بپرسید که خود او پول داده یا نه.

کیف پول، صرافی یا وام‌دهنده باید بداند که پول از حساب خود مشتری آمده است. به سفارش یک `payer` بدهید و هر چه از او می‌دانید پر کنید: کد ملی، موبایل، یا کارت‌هایی که اجازه‌ی پرداخت دارند:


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
$payment = Pardakht::start(new PaymentOrder(
    // ...
    payer: new Payer(
        nationalCode: '0012345679',
        mobile: '09121234567',
        cards: ['6037991234561234'],
    ),
));
```


هر درگاه این‌ها را در فیلدهای خودش می‌گیرد. `customer` که خریدار است چیز دیگری است: درگاه‌ها فقط صفحه‌شان را با آن پر می‌کنند.

## هر درگاه چه چیزی را اجرا می‌کند

| درگاه | کد ملی | موبایل | کارت‌ها | هش کارت |
| --- | --- | --- | --- | --- |
| `zibal` | ✓ | ✓ | ✓ هر چند تا | — |
| `vandar` | ✓ همراه موبایل | — | ✓ تا ۱۰ کارت | ✓ |
| `jibit` | با تنظیم | — | با تنظیم | فقط بله |
| `pasargad` | با تنظیم | با تنظیم | ✓ فقط یکی | ✓ |
| `irankish` | با تنظیم | — | — | — |
| `zarinpal` | — | — | ✓ فقط یکی | ✓ |
| `nextpay` | — | — | ✓ فقط یکی | — |
| `aqayepardakht` | — | — | ✓ فقط یکی | — |
| `novinopay` | — | — | ✓ فقط یکی | — |
| `payping` | — | — | — | فقط بله |
| `saman` | — | — | — | فقط بله |

درگاه‌هایی که اینجا نیستند هیچ‌کدام از این‌ها را ندارند. درگاهی که فقط یک کارت می‌گیرد، اگر چند کارت مجاز داشته باشید چیزی به آن فرستاده نمی‌شود، و تأیید خودش کارت را مقایسه می‌کند.

**هش کارت** همان SHA-256 شماره‌ی کارت است که تأیید، کارت‌های مجاز را با آن مقایسه می‌کند. **فقط بله** یعنی اگر هش یکی باشد کارت مجاز قطعی است، ولی هش متفاوت چیزی را ثابت نمی‌کند، چون درگاه توضیح نداده آن را چطور می‌سازد.

**همراه موبایل** یعنی وندار کد ملی را فقط وقتی بررسی می‌کند که موبایل هم باشد.

**با تنظیم** یعنی درگاه فقط بعد از این که آن را برای حساب شما روشن کند بررسی‌اش می‌کند. اول از درگاه بخواهید، و بعد آن را در `JIBIT_PAYER_CHECKS`، `PASARGAD_PAYER_CHECKS` یا `IRANKISH_PAYER_CHECKS` بنویسید، مثلاً `national_code,cards`. بدون این تنظیم، پکیج نمی‌گوید که درگاه آن را اجرا می‌کند.

قبل از نشان دادن درگاه‌ها بپرسید، و آن‌هایی را که نمی‌توانند از پرداخت‌کننده‌ی شما مطمئن شوند کنار بگذارید:


```go
for _, gateway := range pardakht.Available(ctx, amount) {
	if len(gateway.Enforces(payer)) > 0 {
		// It makes sure of these parts of the payer.
	}
}
```

```rust
for gateway in available(amount).await? {
    if !gateway.enforces(&payer).is_empty() {
        // It makes sure of these parts of the payer.
    }
}
```

```php
foreach (Pardakht::available($amount) as $gateway) {
    if ($gateway->enforces($payer) !== []) {
        // It makes sure of these parts of the payer.
    }
}
```


## تأیید چه می‌گوید


```go
payment, err := pardakht.Verify(ctx, payment, pardakht.Callback(r))
switch payment.PayerMatched {
case pardakht.PayerYes: // the payer is who paid
case pardakht.PayerNo: // another card paid: give the money back
case pardakht.PayerUnknown: // nobody can tell
}
```

```rust
let payment = verify(&payment, Callback::from(&request)).await?;
match payment.payer_matched {
    Some(PayerMatch::Yes) => {}     // the payer is who paid
    Some(PayerMatch::No) => {}      // another card paid: give the money back
    Some(PayerMatch::Unknown) => {} // nobody can tell
    None => {}                      // the order had no payer
}
```

```php
$payment = Pardakht::verify($payment, $request);
match ($payment->payerMatched) {
    PayerMatch::Yes => null,     // the payer is who paid
    PayerMatch::No => null,      // another card paid: give the money back
    PayerMatch::Unknown => null, // nobody can tell
    null => null,                // the order had no payer
};
```


| `payer_matched` | |
| --- | --- |
| `yes` | درگاه از پرداخت‌کننده مطمئن شده، یا هش کارت یکی از کارت‌های مجاز است |
| `no` | کارت دیگری پرداخت کرده است |
| `unknown` | درگاه چیزی از آن را اجرا نمی‌کند، و شماره‌ی پنهان کارت هم خلافش را نمی‌گوید |

- **پرداختی که `no` دارد همچنان پرداخت‌شده است.** پول نزد شماست. سفارش را تحویل ندهید و پول را با `reverse` یا `refund` برگردانید.
- **`yes` درباره‌ی چیزهایی است که در `payer.enforced` آمده‌اند.** اگر آنجا `card` یا `cards` باشد، فقط کارت مقایسه شده است، نه کد ملی.
- درگاهی که قبل از گرفتن پول بفهمد کارت مال کس دیگری است خطای `payer_mismatch` می‌دهد و پرداخت `failed` می‌شود.
- پرداخت هیچ‌وقت کد ملی یا شماره‌ی کامل کارت را نگه نمی‌دارد. هش SHA-256 کارت‌های مجاز را با رقم‌های اول و آخرشان دارد، و از روی این دو می‌شود شماره را پیدا کرد. پس ستون پرداخت را خصوصی نگه دارید و کل پرداخت را هیچ‌وقت به مرورگر نفرستید.

