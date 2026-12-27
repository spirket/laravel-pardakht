# واریز به شبا با وندار، جیبیت، نکست‌پی و آقای پرداخت

پول را فقط یک بار به شبا بفرستید، آن را پیگیری کنید و نرسیدن پاسخ را بدون خطر مدیریت کنید.

با واریز، از حساب خود در وندار، جیبیت یا نکست‌پی به هر شبایی پول می‌فرستید، مثلاً برای یک فروشنده. آقای پرداخت فقط به شباهایی واریز می‌کند که در پنل آن ثبت کرده‌اید.

## تنظیم واریز


```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_PAYOUT_API_KEY=...
JIBIT_PAYOUT_SECRET_KEY=...
JIBIT_PAYOUT_IBAN=IR...

NEXTPAY_WID=...
NEXTPAY_AUTH=...

AQAYEPARDAKHT_ACCOUNT=...
AQAYEPARDAKHT_CODE=...
```


- **وندار:** ابتدا بخش [refresh token](../gateways/#facilitators) آن را بخوانید.
- **جیبیت** ممکن است برای مبلغ‌های بزرگ‌تر آی‌پی سرور شما را بخواهد. بدون `JIBIT_PAYOUT_IBAN`، موجودی `unsupported` است.
- **آقای پرداخت** به `AQAYEPARDAKHT_PIN` هم نیاز دارد.

## ارسال واریز


```go
payout, err := pardakht.SendPayout(ctx, pardakht.Payout{
	ID:      rand.Text(), // برای هر واریز یک شناسه‌ی جدید، حتی پس از یک واریز ناموفق
	Gateway: "vandar",
	Amount:  pardakht.Toman(500_000),
	IBAN:    "IR040620000000203505282003",
	Reason:  "GDDS",
})
// واریز را ذخیره کنید، حتی اگر خطا گرفتید.
```

```rust
let result = send_payout(Payout {
    id: Uuid::now_v7().to_string(), // برای هر واریز یک شناسه‌ی جدید، حتی پس از یک واریز ناموفق
    gateway: "vandar".into(),
    amount: Money::toman(500_000),
    iban: "IR040620000000203505282003".into(),
    reason: "GDDS".into(),
    ..Default::default()
})
.await;
// واریز را ذخیره کنید، حتی اگر خطا گرفتید: در error.payout است.
```

```php
use Illuminate\Support\Str;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;

try {
    $payout = Pardakht::sendPayout(new Payout(
        id: (string) Str::ulid(), // برای هر واریز یک شناسه‌ی جدید، حتی پس از یک واریز ناموفق
        gateway: 'vandar',
        amount: Money::toman(500_000),
        iban: 'IR040620000000203505282003',
        reason: 'GDDS',
    ));
} catch (PaymentException $e) {
    $payout = $e->payout;
}
// آن را ذخیره کنید: یک ستون JSON با cast از نوع Payout::class کافی است.
```


هر ارائه‌دهنده قوانین خود را دارد:

- **وندار** به `reason` نیاز دارد که یکی از کدهای بانک مرکزی است، مانند `GDDS`. مبلغ باید بر حسب تومان عدد کامل باشد.
- **جیبیت** یکی از نام‌های خود را به عنوان `reason` می‌پذیرد. این فیلد می‌تواند خالی باشد.
- **نکست‌پی** به نام صاحب حساب نیاز دارد که با نام `name` در `extra` نوشته می‌شود. شناسه فقط می‌تواند حروف انگلیسی، رقم، `-` و `_` داشته باشد. کارمزد از موجودی شما برداشته می‌شود و کل مبلغ به مقصد می‌رسد.
- **آقای پرداخت** مبلغ را بر حسب تومان کامل و از ۵٬۰۰۰ تومان به بالا می‌پذیرد.

## پیگیری واریز

بانک‌ها پول را در چرخه‌های زمانی جابه‌جا می‌کنند، بنابراین واریز مدتی `pending` می‌ماند. وضعیت آن را از یک job بررسی کنید:


```go
payout, err = pardakht.PayoutStatus(ctx, payout)
payout, err = pardakht.CancelPayout(ctx, payout) // فقط در وندار، پیش از شروع کار بانک
balance, err := pardakht.BalanceOf(ctx, "vandar")
```

```rust
let payout = payout_status(&payout).await?;
let payout = cancel_payout(&payout).await?; // فقط در وندار، پیش از شروع کار بانک
let balance = balance_of("vandar").await?;
```

```php
$payout = Pardakht::payoutStatus($payout);
$payout = Pardakht::cancelPayout($payout); // فقط در وندار، پیش از شروع کار بانک
$balance = Pardakht::balanceOf('vandar');
```


| وضعیت | معنی |
| --- | --- |
| `pending` | پول در راه است |
| `paid` | پول رسیده است. بانک هنوز ممکن است آن را برگرداند، مثلاً از یک حساب بسته، و در این صورت واریز `failed` می‌شود |
| `canceled` | خودتان واریز را لغو کرده‌اید |
| `failed` | پول ارسال نشده یا برگشته است |
| `unknown` | پاسخ نرسیده یا فقط بخشی از آن رسیده است |

- **نکست‌پی** فقط وضعیت واریزی را که رسیده باشد مستند کرده است. پیش از آن `unknown_result` می‌گیرید، عبارت خود درگاه در `bank_code` می‌آید و وضعیت واریز تغییر نمی‌کند. اگر این حالت بیش از یک یا دو روز طول کشید، پنل نکست‌پی را بررسی کنید.
- **آقای پرداخت** شناسه‌ی شما را ذخیره نمی‌کند، بنابراین نمی‌تواند واریزی را که پاسخ آن نرسیده است پیدا کند.

## وقتی پاسخ واریز نمی‌رسد

> [!WARNING]
> پس از `unknown` پول را دوباره ارسال نکنید. چند دقیقه صبر کنید و ابتدا وضعیت را بررسی کنید.

اگر وضعیت `failed` یا `canceled` بود، یک واریز با شناسه‌ی جدید ارسال کنید. اگر `unknown` ماند یا ارائه‌دهنده آقای پرداخت است، پنل ارائه‌دهنده را بررسی کنید.

پکیج هیچ‌وقت یک واریز را دو بار ارسال نمی‌کند. اگر واریز `tracking_code` داشته باشد یا `pending` نباشد، خطای `invalid_state` می‌گیرید. اگر دو درخواست یک شناسه را بفرستند، درخواست دوم پاسخ اول را می‌گیرد، یا اگر آن پاسخ نرسیده باشد، خطای `unknown_result`. پکیج این را ۳۰ روز در کش به یاد دارد. پس واریز را با شناسه‌ی آن پیش از ارسال ذخیره کنید و وقتی job دوباره اجرا می‌شود، همان شناسه را بفرستید. پکیج واریزها را در جدول‌های خود ذخیره نمی‌کند، پس خودتان آن‌ها را ذخیره کنید. هر عملیات یک ایونت دارد: `PayoutEvent` در Go و `PayoutFinished` در Rust و PHP.

