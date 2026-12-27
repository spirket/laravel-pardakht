<div dir="rtl">

# درگاه پرداخت و خرید اقساطی برای لاراول در PHP، Go و Rust

با این پکیج از [Laravel Go](https://github.com/laravel/go-framework)، [Laravel Rust](https://github.com/laravel/rust-framework) و [Laravel برای PHP](https://github.com/laravel/framework) نسخه‌های ۱۰ تا ۱۳ پرداخت می‌گیرید: از طریق ۲۴ درگاه مثل ملت، سامان، سداد، پارسیان، پاسارگاد، زرین‌پال، زیبال، جیبیت و وندار، و خرید اعتباری و اقساطی (BNPL) با ۸ سرویس مثل اسنپ‌پی، دیجی‌پی، ترب‌پی، ازکی‌وام و تارا. [English](README.md)

- **خروجی یکسان:** همه‌ی درگاه‌ها یک نوع سفارش می‌گیرند و یک نوع پرداخت برمی‌گردانند.
- **خطای یکسان:** حدود ۶۵۰ کد درگاه‌ها به ۳۳ کد و ۹ وضعیت استاندارد تبدیل می‌شوند. مثلاً `115` زیبال و `166` پی‌پینگ هر دو `invalid_ip` هستند، و کد و پیام خود بانک را هم دارید.
- **چند درگاه هم‌زمان،** و چند حساب از یک درگاه، از `.env` یا از دیتابیس خودتان، هر کدام با اولویت و سقف خودش.
- **چه کسی پول داده:** به سفارش یک پرداخت‌کننده بدهید تا تأیید بگوید پول از کارت خود او آمده یا نه، در درگاه‌هایی که می‌توانند ثابتش کنند.
- **امن برای پول:** برای callback تکراری، دو callback هم‌زمان، callback یک پرداخت دیگر، مبلغ اشتباه و پاسخی که گم شده، قاعده و تست جدا دارد.
- **ریال و تومان قاطی نمی‌شوند،** چون مبلغ همیشه با `rial(...)` یا `toman(...)` ساخته می‌شود.
- **لاگ کامل** از همه‌ی درخواست‌ها، بدون کلید، توکن و شماره‌ی کامل کارت.
- **استعلام و واریز** با وندار، جیبیت و نکست‌پی، و واریز با آقای پرداخت: این که کارت یا شبا مال کیست، موبایل مال صاحب کد ملی هست یا نه، چه کسی برای یک شرکت امضا می‌کند، و فرستادن پول به یک شبا.
- **دیتابیس مال شماست:** پکیج هیچ migration، route یا view را خودش اضافه نمی‌کند. پرداخت را کنار سفارش خودتان نگه دارید، یا دو جدول پکیج را publish کنید.
- **رفتار یکسان در هر سه زبان:** هر سه با درخواست‌ها و پاسخ‌های یکسان تست می‌شوند.

فهرست [هر درگاه از روی چه نوشته شده است](#sources-fa) می‌گوید کدام درگاه‌ها از روی مستندات خودشان نوشته شده‌اند. هر درگاه تازه را [قبل از استفاده‌ی واقعی](#live-fa) با یک پرداخت کوچک شروع کنید.

## فهرست

[نصب](#install-fa) · [گرفتن پرداخت](#pay-fa) · [درگاه‌ها](#gateways-fa) · [چند درگاه هم‌زمان](#several-fa) · [صفحه‌ی انتخاب درگاه](#checkout-fa) · [چه کسی باید پرداخت کند](#payer-fa) · [خرید اقساطی](#bnpl-fa) · [برگشت پول و کارهای دیگر](#refund-fa) · [استعلام](#inquiries-fa) · [واریز به شبا](#payouts-fa) · [وضعیت‌ها](#statuses-fa) · [خطاها](#errors-fa) · [پاسخ گم‌شده](#lost-fa) · [لاگ](#logs-fa) · [رویدادها](#events-fa) · [ذخیره‌ی پرداخت‌ها](#store-fa) · [توسعه و تست](#fake-fa) · [درگاه دلخواه](#own-fa) · [تنظیمات](#settings-fa) · [قبل از استفاده‌ی واقعی](#live-fa)

<a name="install-fa"></a>

## نصب

</div>

| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-pardakht` |
| **Rust** | `cargo add laravel-pardakht` |
| **PHP** | `composer require spirket/laravel-pardakht` |

<div dir="rtl">

در Go و Rust درگاه‌هایی را که برنامه استفاده می‌کند فهرست کنید:

</div>

```go
import (
	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/torobpay"
	"github.com/spirket/laravel-pardakht/zarinpal"
)

laravel.Options{
	Packages: []laravel.Package{pardakht.New(zarinpal.New(), torobpay.New())},
}
```

```rust
use laravel::Application;
use laravel_pardakht::PardakhtServiceProvider;
use laravel_pardakht::gateways::{TorobPay, Zarinpal};

Application::configure().with_providers(|providers| {
    providers.add(
        PardakhtServiceProvider::new()
            .gateway(Zarinpal::default())
            .gateway(TorobPay::default()),
    );
})
```

<div dir="rtl">

در PHP لازم نیست چیزی فهرست کنید: هر درگاهی که تنظیماتش در `.env` باشد فعال است.

</div>

```ini
ZARINPAL_MERCHANT_ID=your-merchant-id
ZARINPAL_SANDBOX=true

TOROBPAY_CLIENT_ID=...
TOROBPAY_CLIENT_SECRET=...
TOROBPAY_USERNAME=...
TOROBPAY_PASSWORD=...
```

<div dir="rtl">

در Go و Rust اگر یک درگاه فهرست‌شده تنظیم لازمی را نداشته باشد، برنامه بالا نمی‌آید. در PHP درگاهی که هیچ تنظیمی ندارد خاموش است، و درگاهی که فقط بخشی از تنظیماتش پر شده خطا می‌دهد.

<a name="pay-fa"></a>

## گرفتن پرداخت

هر پرداخت دو درخواست دارد: یکی آن را شروع می‌کند و مشتری را به درگاه می‌فرستد، و دیگری وقتی مشتری برگشت آن را تأیید می‌کند.

### نگه داشتن پرداخت کنار سفارش

برای سفارش‌هایتان یک ستون JSON برای پرداخت بگذارید که بتواند null باشد؛ اینجا اسمش `payment` است:

</div>

```go
Payment *db.JSON[pardakht.Payment] `json:"payment"` // in models.Order
```

```rust
pub payment: Option<Json<Payment>>, // in models::Order; Json is laravel::db::Json
```

```php
use Negahi\Pardakht\Payment;

protected $casts = ['payment' => Payment::class]; // in App\Models\Order
```

<div dir="rtl">

### شروع

پرداخت را شروع کنید، ذخیره کنید و مشتری را به درگاه بفرستید:

</div>

```go
func Pay(r *web.Request) *web.Response {
	order, err := model.FromRoute[models.Order](r)
	if err != nil {
		return web.Fail(err)
	}
	back, err := urls.Route(r, "payments.callback", order.ID)
	if err != nil {
		return web.Fail(err)
	}

	payment, err := pardakht.Start(r, pardakht.Order{
		ID:          rand.Text(), // a new one for each try
		Amount:      pardakht.Toman(250_000),
		CallbackURL: back,
	})
	if err != nil {
		return web.Fail(err)
	}
	if err := model.Update(r, &order, db.Values{"payment": payment}); err != nil {
		return web.Fail(err)
	}

	return pardakht.Redirect(payment)
}
```

```rust
pub async fn pay(mut order: Order) -> laravel::Result<Response> {
    let payment = laravel_pardakht::start(laravel_pardakht::Order {
        id: Uuid::now_v7().to_string(), // a new one for each try
        amount: Money::toman(250_000),
        callback_url: route!(callback, order.id)?,
        ..Default::default()
    })
    .await?;
    update!(order { payment: Some(Json(payment.clone())) }).await?;

    Ok(redirect(&payment))
}
```

```php
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order as PaymentOrder;

public function pay(Order $order)
{
    $payment = Pardakht::start(new PaymentOrder(
        id: (string) Str::ulid(), // a new one for each try
        amount: Money::toman(250_000),
        callbackUrl: route('payments.callback', $order),
    ));
    $order->update(['payment' => $payment]);

    return Pardakht::redirect($payment);
}
```

<div dir="rtl">

### تأیید در callback

وقتی مشتری برگشت، پرداختی را که ذخیره کرده بودید تأیید (verify) کنید. پول فقط بعد از تأیید مال شماست. تسویه (settle) پرداخت را در سرویس‌هایی که لازم دارند نهایی می‌کند و در بقیه کاری نمی‌کند، پس همیشه صدایش بزنید:

</div>

```go
func Callback(r *web.Request) *web.Response {
	order, err := model.FromRoute[models.Order](r)
	if err != nil {
		return web.Fail(err)
	}
	if order.Payment == nil {
		return web.Abort(http.StatusNotFound)
	}

	payment, failed := pardakht.Verify(r, order.Payment.V, pardakht.Callback(r))
	if failed == nil {
		payment, failed = pardakht.Settle(r, payment)
	}
	if err := model.Update(r, &order, db.Values{"payment": payment}); err != nil {
		return web.Fail(err)
	}

	switch {
	case payment.Paid():
		return web.Text("پرداخت شد. کد پیگیری: " + payment.TrackingCode)
	case payment.Status == pardakht.StatusUnknown || pardakht.CodeOf(failed) == pardakht.InProgress:
		return web.Text("پرداخت شما در حال بررسی است.")
	default:
		return web.Text("پرداخت انجام نشد.")
	}
}
```

```rust
pub async fn callback(mut order: Order, request: Request) -> laravel::Result<String> {
    let started = order.payment.as_deref().cloned().unwrap_or_default();
    let mut result = verify(&started, Callback::from(&request)).await;
    if let Ok(payment) = &result {
        result = settle(payment).await;
    }
    let (payment, code) = match result {
        Ok(payment) => (payment, None),
        Err(error) => (error.payment.map_or(started, |payment| *payment), Some(error.code)),
    };
    update!(order { payment: Some(Json(payment.clone())) }).await?;

    Ok(if payment.paid() {
        format!("پرداخت شد. کد پیگیری: {}", payment.tracking_code)
    } else if payment.status == Status::Unknown || code == Some(Code::InProgress) {
        "پرداخت شما در حال بررسی است.".to_owned()
    } else {
        "پرداخت انجام نشد.".to_owned()
    })
}
```

```php
public function callback(Request $request, Order $order)
{
    abort_if($order->payment === null, 404);
    $payment = $order->payment;
    $reason = null;
    try {
        $payment = Pardakht::verify($payment, $request);
        $payment = Pardakht::settle($payment);
    } catch (PaymentException $e) {
        $payment = $e->payment ?? $payment;
        $reason = $e->reason;
    }
    $order->update(['payment' => $payment]);

    return match (true) {
        $payment->paid() => "پرداخت شد. کد پیگیری: $payment->trackingCode",
        $payment->status === Status::Unknown, $reason === Code::InProgress => 'پرداخت شما در حال بررسی است.',
        default => 'پرداخت انجام نشد.',
    };
}
```

<div dir="rtl">

### آدرس‌ها

بعضی درگاه‌ها مشتری را با `POST` از سایت خودشان برمی‌گردانند. پس آدرس callback باید هر دو متد را بپذیرد و بررسی CSRF نداشته باشد:

</div>

```go
route.Post("/orders/{order}/pay", payments.Pay)
route.Get("/payments/{order}/callback", payments.Callback).Name("payments.callback")
route.Post("/payments/{order}/callback", payments.Callback).Without(middleware.ValidateCSRFToken{})
```

```rust
route.post("/orders/{order}/pay", payments::pay);
route
    .on(&[Method::GET, Method::POST], "/payments/{order}/callback", payments::callback)
    .without_middleware::<PreventRequestForgery>();
```

```php
Route::match(['get', 'post'], '/payments/{order}/callback', [PaymentController::class, 'callback'])->name('payments.callback');

// bootstrap/app.php. In Laravel 10, it is $except in app/Http/Middleware/VerifyCsrfToken.php.
$middleware->validateCsrfTokens(except: ['payments/*/callback']);
```

<div dir="rtl">

<a name="spa-fa"></a>

### فرستادن مشتری از SPA

`redirect_url` و `redirect_fields` بخشی از API پایدار پکیج‌اند و مرورگر به چیز دیگری نیاز ندارد. `Redirect`، `redirect` و `Pardakht::redirect()` فقط کمکی برای صفحه‌هایی هستند که سرور می‌سازد. برای Vue، React یا اپلیکیشن موبایل، در پاسخ شروع پرداخت همین دو را بفرستید:

</div>

```go
return web.JSON(map[string]any{
	"redirect_url":    payment.RedirectURL,
	"redirect_fields": payment.RedirectFields,
})
```

```rust
Ok(Json(json!({
    "redirect_url": payment.redirect_url,
    "redirect_fields": payment.redirect_fields,
})))
```

```php
return response()->json([
    'redirect_url' => $payment->redirectUrl,
    'redirect_fields' => $payment->redirectFields,
]);
```

<div dir="rtl">

اگر فیلدی باشد، مرورگر باید آن‌ها را با یک فرم POST کند. اگر نباشد، فقط آدرس را باز می‌کند:

</div>

```js
function goToGateway({ redirect_url, redirect_fields }) {
  const fields = Object.entries(redirect_fields ?? {});
  if (!fields.length) {
    location.assign(redirect_url);
    return;
  }
  const form = Object.assign(document.createElement("form"), { method: "POST", action: redirect_url });
  for (const [name, value] of fields) {
    form.append(Object.assign(document.createElement("input"), { type: "hidden", name, value }));
  }
  document.body.append(form);
  form.submit();
}
```

<div dir="rtl">

- فرم را از خود صفحه بفرستید، نه با `fetch`، چون مشتری باید به آنجا برود.
- همه‌ی مقدارهای `redirect_fields` متن هستند و اسم‌ها نباید عوض شوند.
- فقط همین دو را به مرورگر بفرستید، نه کل پرداخت را.
- callback همچنان یک آدرس از سرور شماست. بعد از تأیید، مشتری را از آنجا به یک صفحه‌ی SPA بفرستید.

### چهار نکته‌ی مهم

- **روی callback لاگین نخواهید.** مرورگر با `POST` از یک سایت دیگر، کوکی session را نمی‌فرستد.
- **مبلغ یا شناسه را هیچ‌وقت از callback نگیرید.** پکیج callback را با پرداختی که به آن می‌دهید مقایسه می‌کند و callback یک پرداخت دیگر را رد می‌کند.
- **سفارش را فقط یک بار تحویل دهید.** سفارش را با یک کوئری که شرط `where paid_at is null` دارد پرداخت‌شده کنید و فقط وقتی تحویل دهید که یک ردیف عوض شده باشد. مشتری می‌تواند callback را دو بار باز کند. در این حالت پرداخت `already_verified` دارد، ولی فقط سفارش شما می‌داند که تحویل شده است یا نه.
- **برای هر تلاش یک شناسه‌ی جدید بسازید.** بیشتر درگاه‌ها شناسه‌ی تکراری را رد می‌کنند.

### یک پرداخت چه چیزهایی دارد

| JSON | |
| --- | --- |
| `id`، `gateway`، `amount` | شناسه‌ی شما، اسم درگاه و مبلغ به ریال |
| `status` | یکی از [وضعیت‌ها](#statuses-fa) |
| `token` | اسم پرداخت نزد درگاه |
| `tracking_code` | کد پیگیری که به مشتری نشان می‌دهید |
| `reference` | شماره‌ی خود بانک، اگر درگاه آن را بگوید |
| `card` | شماره‌ی کارت، با رقم‌های وسطِ پنهان |
| `card_hash` | هش SHA-256 شماره‌ی کارت، اگر درگاه آن را بگوید |
| `payer_matched` | `yes`، `no` یا `unknown`، برای سفارشی که [پرداخت‌کننده](#payer-fa) دارد |
| `payer` | چیزی که تأیید، پرداخت‌کننده را با آن مقایسه می‌کند |
| `already_verified` | قبلاً یک بار تأیید شده است |
| `redirect_url`، `redirect_fields` | جایی که مشتری پرداخت می‌کند |
| `meta` | چیزهایی که درگاه بعداً لازم دارد |

Go و Rust همین فیلدها را به سبک خودشان دارند و در PHP به شکل `$payment->trackingCode` هستند.

### ذخیره در دیتابیس

خروجی پکیج همیشه یک شیء با نوع مشخص است، نه یک آرایه‌ی بی‌نام‌ونشان، و برای همه‌ی درگاه‌ها یکی است: پرداخت، برگشت پول، واریز و جواب هر استعلام. همه‌ی این‌ها در یک ستون JSON ذخیره می‌شوند و به همان شکل برمی‌گردند:

</div>

```go
Payment *db.JSON[pardakht.Payment] `json:"payment"` // a JSON column that can be null
Refund  *db.JSON[pardakht.Refund]  `json:"refund"`
Account *db.JSON[pardakht.Account] `json:"account"` // the answer of an inquiry
```

```rust
pub payment: Option<Json<Payment>>, // a JSON column that can be null
pub refund: Option<Json<Refund>>,
pub account: Option<Json<Account>>, // the answer of an inquiry
```

```php
protected $casts = [
    'payment' => Payment::class, // a JSON column that can be null
    'refund' => Refund::class,
    'account' => Account::class, // the answer of an inquiry
];

$order->update(['payment' => $payment]);
$order->payment->trackingCode; // it is a Payment again

// Without a model, or for an API:
$array = $payment->toArray();
$payment = Payment::fromArray($array);
```

<div dir="rtl">

کل پرداخت را ذخیره کنید، چون کارهای بعدی به همه‌ی آن نیاز دارند. اگر می‌خواهید با بخشی از آن جست‌وجو کنید، مثلاً کد پیگیری، آن را در یک ستون جدا هم نگه دارید، یا بگذارید پکیج [پرداخت‌ها را ذخیره کند](#store-fa).

<a name="gateways-fa"></a>

## درگاه‌ها

همه‌ی درگاه‌ها پرداخت می‌گیرند (`start`) و آن را تأیید می‌کنند (`verify`). جدول می‌گوید با هر درگاه چه کارهای دیگری می‌توانید بکنید:

- **لغو پرداخت (`reverse`)** کمی بعد از پرداخت، کل پول را به مشتری برمی‌گرداند. مثلاً وقتی کالا تمام شده است.
- **پس دادن پول (`refund`)** بعداً هم کار می‌کند، برای کل پول یا بخشی از آن. مثلاً وقتی مشتری کالا را مرجوع می‌کند.
- **پرسیدن وضعیت (`status`)** می‌گوید پرداخت انجام شده یا نه، و چیزی را عوض نمی‌کند. وقتی به کار می‌آید که پاسخ درگاه نرسیده است.

در جدول:

- **✓** یعنی با پکیج انجامش می‌دهید. نوشته‌ی کنارش محدودیت خود درگاه است.
- **در پکیج نیست** یعنی درگاه آن را دارد، ولی باید در پنل درگاه یا با API خودش انجامش دهید. مستنداتش عمومی نیست، چیزی می‌خواهد که در پرداخت نیست، یا هنوز اضافه‌اش نکرده‌ایم.
- **—** یعنی در مستندات خود درگاه نیست.
- **?** یعنی مستندات کامل درگاه را پیدا نکردیم، پس شاید آن را داشته باشد. از خود درگاه بپرسید.

| درگاه | لغو پرداخت | پس دادن پول | پرسیدن وضعیت | کارهای دیگر |
| --- | --- | --- | --- | --- |
| **بانک‌ها** | | | | |
| `saman` | ✓ تا ۵۰ دقیقه بعد | — | — | — |
| `mellat` | ✓ قبل از تسویه، تا ۳ ساعت | ✓ کل پول یا بخشی، بعد از تسویه | ✓ | ✓ تسویه |
| `parsian` | ✓ | در پکیج نیست | ? | ? |
| `sadad` | ? | در پکیج نیست | ? | ? |
| `pasargad` | ✓ قبل از تأیید | در پکیج نیست | ✓ | — |
| `irankish` | ✓ فقط همان روز | — | ✓ | — |
| `asanpardakht` | ✓ قبل از تسویه | — | — | ✓ تسویه |
| `sepehr` | ✓ | ? | ? | ? |
| **پرداخت‌یارها** | | | | |
| `zarinpal` | ✓ تا ۳۰ دقیقه بعد | ✓ کل پول یا بخشی | ✓ | — |
| `zibal` | — | ✓ کل پول یا بخشی | ✓ | — |
| `jibit` | ✓ فقط بعضی حساب‌ها | ✓ کل پول یا بخشی | ✓ | ✓ استعلام، واریز به شبا |
| `vandar` | — | ✓ کل پول یا بخشی | ✓ | ✓ استعلام، واریز به شبا |
| `payping` | ✓ تا ۳۰ دقیقه بعد | — | ✓ | — |
| `nextpay` | ✓ تا ۲۰ دقیقه بعد | — | — | ✓ استعلام، واریز به شبا |
| `aqayepardakht` | — | — | ✓ | ✓ واریز به شبا |
| `novinopay` | — | — | — | — |
| `sepal` | — | — | ✓ | — |
| `paystar` | — | — | ✓ | — |
| `bitpay` | ? | ? | ? | ? |
| `shepa` | — | ✓ کل پول یا بخشی | — | — |
| `parspal` | — | — | ✓ | — |
| `irandargah` | — | در پکیج نیست | ✓ | — |
| `payfa` | ? | ? | ? | ? |
| `sepordeh` | — | — | ✓ تا ۲۴ ساعت بعد | — |
| **خرید اقساطی (BNPL)** | | | | |
| `digipay` | — | ✓ کل پول یا بخشی | — | ✓ اعلام تحویل |
| `torobpay` | — | ✓ فقط کل پول | ✓ | ✓ تسویه، کم کردن مبلغ، امکان خرید اقساطی |
| `snapppay` | ✓ قبل از تسویه | ✓ فقط کل پول | ✓ | ✓ تسویه، کم کردن مبلغ، امکان خرید اقساطی |
| `azki` | ✓ | ? | ✓ | ? |
| `tara` | ? | ? | ? | ? |
| `bajet` | ? | ? | ✓ | ? |
| `vibe` | ? | ? | ? | ? |
| `etebarino` | ? | ? | ? | ? |

معنی **کارهای دیگر**:

- **تسویه (settle)** بعد از تأیید، پرداخت را تمام می‌کند. بدون آن ممکن است پول به مشتری برگردد.
- **اعلام تحویل (deliver)** به سرویس خبر می‌دهد که کالا به دست مشتری رسیده است.
- **کم کردن مبلغ (update)** بعد از خرید، مبلغ سفارش را کم می‌کند. مثلاً وقتی مشتری یکی از کالاها را پس می‌دهد.
- **امکان خرید اقساطی** می‌گوید مشتری می‌تواند این مبلغ را قسطی بخرد یا نه.
- **[استعلام](#inquiries-fa)** می‌گوید کارت، شبا یا موبایل مال کیست.
- **[واریز به شبا](#payouts-fa)** از حساب شما به یک شبا پول می‌فرستد.

کاری که اینجا ✓ ندارد خطای `unsupported` می‌دهد و درخواستی فرستاده نمی‌شود.

بعضی از این‌ها شرط دارند:

- **پاسارگاد** فقط تا قبل از تأیید پرداخت را لغو می‌کند، چون تأیید آن را همان لحظه قطعی می‌کند. بعد از آن برگشت پول دارد، ولی شماره‌ی کامل کارت مشتری را می‌خواهد که در هیچ پرداختی نیست.
- **ملت** فقط پول پرداختی را برمی‌گرداند که تسویه‌اش کرده‌اید، از اعتباری که فروشگاه شما آنجا دارد؛ اگر کافی نباشد خطای `insufficient_balance` می‌دهد. ممکن است برای ترمینال شما روشن نباشد، پس از به‌پرداخت بخواهید. یک پرداخت می‌تواند چند برگشت داشته باشد، تا سقف مبلغش. شناسه‌ی برگشت نباید شناسه‌ی یک سفارش هم باشد. ملت برگشت را فقط با شماره‌ای که در پاسخش داده پیدا می‌کند: اگر آن پاسخ گم شود برگشت `unknown` می‌ماند، و قبل از فرستادن دوباره باید یک نفر پنل ملت را ببیند. `RefundStatus` از روی راهنمای قدیمی‌تر بانک (سال ۲۰۱۰) است.
- **سداد و پارسیان** برگشت پول دارند، ولی به شکل سرویسی جدا با حساب خودش. برای سداد، دو پکیج متن‌بازی که صدایش می‌زنند آدرس و امضای متفاوتی دارند، و برای پارسیان فقط یک پکیج هست. با پول حدس نمی‌زنیم، پس این‌ها منتظر مستنداتشان می‌مانند.
- **ایران‌کیش** پرداختی را هم که مشتری‌اش برنگشته پیدا می‌کند. اگر وضعیتش `pending` بود یعنی مشتری پرداخت کرده و شما تأیید نکرده‌اید: تأیید را با همان پرداختی که وضعیت برگردانده و بدون callback صدا بزنید. پرداختی که کسی پولش را نداده خطا می‌دهد، مثل `in_progress`.
- **ایران‌کیش و سپهر** فقط برای ترمینالی لغو می‌کنند که اجازه‌اش را دارد. آن را از بانک بخواهید. ایران‌کیش تا ساعت ۲۳:۴۵ همان روز لغو می‌کند.
- **آسان‌پرداخت** تا قبل از تسویه لغو می‌کند، و ۳ ساعت بعد از پرداخت خودش تسویه می‌کند.
- **زرین‌پال** برای برگشت پول `ZARINPAL_ACCESS_TOKEN` و `ZARINPAL_TERMINAL_ID` می‌خواهد، و محیط تستش آن را ندارد. این از روی SDKهای خود زرین‌پال نوشته شده، چون مستنداتش الان صفحه‌ای برای برگشت پول ندارد. بعداً نمی‌تواند بگوید برگشت به کجا رسید، پس `RefundStatus` خطای `unsupported` می‌دهد. اگر برگشتی `unknown` شد، قبل از فرستادن دوباره پنل زرین‌پال را ببینید.
- **زیبال** پول را از حساب بانکی شرکت شما که به آن وصل است برمی‌گرداند، و `ZIBAL_ACCESS_TOKEN` و `ZIBAL_ACCOUNT_ID` می‌خواهد. اگر کل پرداخت را برگردانید و بانک هنوز بتواند، پول همان لحظه برمی‌گردد.
- **شپا** پول را از موجودی سرویس استردادش برمی‌گرداند، که باید از شپا بخواهید روشنش کند. بعداً نمی‌تواند بگوید برگشت به کجا رسید، پس `RefundStatus` خطای `unsupported` می‌دهد.
- **ایران‌درگاه** برگشت پول دارد، ولی مستنداتش فقط آدرس آن را گفته و فیلدهایش را نه.
- **پی‌پینگ** فقط وضعیت پرداخت موفق را توضیح داده، و بقیه با شماره‌ی خودش `unknown_error` می‌آیند. فقط پرداختی را لغو می‌کند که با `isReversible` در `extra` سفارش شروع شده باشد.
- **وندار** فقط پول پرداخت‌هایی را برمی‌گرداند که از سامان یا به‌پرداخت رد شده‌اند.
- **آقای پرداخت** برای وضعیت `AQAYEPARDAKHT_ACCOUNT` و `AQAYEPARDAKHT_CODE` می‌خواهد. فقط می‌گوید مشتری پرداخت کرده و نمی‌گوید شما تأییدش کرده‌اید یا نه، پس پرداخت تا وقتی تأییدش کنید `pending` می‌ماند. پرداختی که انجام نشده خطای `in_progress` می‌دهد.

<a name="banks-fa"></a>

### بانک‌ها

| اسم | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- |
| `saman` | | ۳۰ دقیقه |
| `mellat` | | |
| `parsian` | | |
| `sadad` | | |
| `pasargad` | | ۱۰ دقیقه |
| `irankish` | | |
| `asanpardakht` | | ۳۰ دقیقه |
| `sepehr` | | |

خانه‌ی خالی یعنی محدودیتی نمی‌شناسیم. مبلغ خارج از محدوده، قبل از فرستادن هر درخواستی خطای `amount_out_of_range` می‌دهد.

خط‌های درگاه خودتان را در `.env` بگذارید:

</div>

**`saman`**

```ini
SAMAN_TERMINAL_ID=
```

**`mellat`**

```ini
MELLAT_TERMINAL_ID=
MELLAT_USERNAME=
MELLAT_PASSWORD=
```

**`parsian`**

```ini
PARSIAN_PIN=
```

**`sadad`**

```ini
SADAD_MERCHANT_ID=
SADAD_TERMINAL_ID=
SADAD_KEY=
```

**`pasargad`**

```ini
PASARGAD_USERNAME=
PASARGAD_PASSWORD=
PASARGAD_TERMINAL_NUMBER=

# Optional: another address
# PASARGAD_URL=https://pep.shaparak.ir/dorsa1

# For the payer, only after the gateway turned it on for you
# PASARGAD_PAYER_CHECKS=national_code,mobile
```

**`irankish`**

```ini
IRANKISH_TERMINAL_ID=
IRANKISH_ACCEPTOR_ID=
IRANKISH_PASSWORD=
IRANKISH_PUBLIC_KEY="-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----"

# For the payer, only after the gateway turned it on for you
# IRANKISH_PAYER_CHECKS=national_code
```

**`asanpardakht`**

```ini
ASANPARDAKHT_USERNAME=
ASANPARDAKHT_PASSWORD=
ASANPARDAKHT_MERCHANT_CONFIG_ID=
```

**`sepehr`**

```ini
SEPEHR_TERMINAL_ID=
```

<div dir="rtl">

درباره‌ی سامان سه چیز را بدانید:

- آی‌پی سرورتان را به سامان بدهید، وگرنه هیچ پرداختی شروع نمی‌شود.
- مشتری با فرمی به درگاه می‌رود که مرورگر آن را می‌فرستد، پس از redirect خود پکیج استفاده کنید، یا [فرم را خودتان بفرستید](#spa-fa). صفحه‌ی پرداخت فقط وقتی باز می‌شود که مرورگر بگوید از کدام سایت آمده است، پس `Referrer-Policy: no-referrer` نفرستید.
- سامان پرداخت را با رسیدی می‌شناسد که در callback می‌آید. اگر مشتری برنگردد رسیدی نیست، پس تأیید خطای `in_progress` می‌دهد و سامان بعد از ۳۰ دقیقه پول را برمی‌گرداند. پکیج رسیدی را که در یک روز گذشته برای پرداخت دیگری آمده باشد قبول نمی‌کند. این را در cache نگه می‌دارد، پس cache باید بین همه‌ی سرورهایتان مشترک باشد.

ترمینالی که بلوپی دارد تنظیمی نمی‌خواهد: پرداخت به آدرسی می‌رود که سامان جواب می‌دهد.

بیشتر بانک‌های دیگر هم آی‌پی سرورتان را می‌خواهند، و این‌ها را هم بدانید:

- **ملت و آسان‌پرداخت** بعد از تأیید وضعیت `verified` می‌دهند و اگر کسی تسویه نکند پول را برمی‌گردانند. تسویه را همیشه صدا بزنید، مثل نمونه‌ی بالا.
- **شماره‌ی سفارش در بانک:** ملت، پارسیان، سداد، پاسارگاد، ایران‌کیش، آسان‌پرداخت، سپهر، بیت‌پی و اعتبارینو فقط عدد می‌گیرند. اگر شناسه‌ی شما عددی تا ۱۵ رقم باشد همان فرستاده می‌شود، وگرنه پکیج ۱۵ رقم از روی آن می‌سازد که همیشه یکی است. در Go، `pardakht.Number(id)` آن را نشان می‌دهد.
- **ایران‌کیش** یک کلید عمومی می‌دهد. متن PEM را در `.env` در یک خط بگذارید، داخل گیومه و با `\n` به جای پایان هر خط.
- **سپهر** روی پورت 8081 کار می‌کند، پس فایروال سرورتان باید اجازه‌ی خروج به آن را بدهد.

<a name="facilitators-fa"></a>

### پرداخت‌یارها

| اسم | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- |
| `zarinpal` | تا ۱۰۰٬۰۰۰٬۰۰۰ | |
| `zibal` | ۱۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `jibit` | ۵۰۰ تا ۲۰۰٬۰۰۰٬۰۰۰ | |
| `vandar` | از ۱۰۰ | ۲۰ دقیقه |
| `payping` | | ۱۰ دقیقه |
| `nextpay` | | ۱۰ دقیقه |
| `aqayepardakht` | ۱٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `novinopay` | ۲٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `sepal` | از ۱۰٬۰۰۰ | |
| `paystar` | ۱۰٬۰۰۰ تا ۵۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `bitpay` | از ۱۰۰ | |
| `shepa` | | ۱۵ دقیقه |
| `parspal` | | |
| `irandargah` | ۱۰٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `payfa` | | |
| `sepordeh` | | |

خط‌های درگاه خودتان را در `.env` بگذارید:

</div>

**`zarinpal`**

```ini
ZARINPAL_MERCHANT_ID=

# For tests
# ZARINPAL_SANDBOX=true

# For refunds
# ZARINPAL_ACCESS_TOKEN=
# ZARINPAL_TERMINAL_ID=
```

**`zibal`**

```ini
ZIBAL_MERCHANT=

# For tests
# ZIBAL_MERCHANT=zibal

# For refunds
# ZIBAL_ACCESS_TOKEN=
# ZIBAL_ACCOUNT_ID=
```

**`jibit`**

```ini
JIBIT_API_KEY=
JIBIT_SECRET_KEY=

# For inquiries
# JIBIT_INQUIRY_API_KEY=
# JIBIT_INQUIRY_SECRET_KEY=

# For payouts
# JIBIT_PAYOUT_API_KEY=
# JIBIT_PAYOUT_SECRET_KEY=
# JIBIT_PAYOUT_IBAN=

# For the payer, only after the gateway turned it on for you
# JIBIT_PAYER_CHECKS=national_code,cards
```

**`vandar`**

```ini
VANDAR_API_KEY=

# For refunds, inquiries, and payouts
# VANDAR_BUSINESS=
# VANDAR_REFRESH_TOKEN=
```

**`payping`**

```ini
PAYPING_TOKEN=
```

**`nextpay`**

```ini
NEXTPAY_API_KEY=

# For inquiries
# NEXTPAY_INQUIRY_API=

# For payouts
# NEXTPAY_WID=
# NEXTPAY_AUTH=
```

**`aqayepardakht`**

```ini
AQAYEPARDAKHT_PIN=

# For tests
# AQAYEPARDAKHT_PIN=sandbox

# For the status and payouts
# AQAYEPARDAKHT_ACCOUNT=
# AQAYEPARDAKHT_CODE=
```

**`novinopay`**

```ini
NOVINOPAY_MERCHANT_ID=

# For tests
# NOVINOPAY_MERCHANT_ID=test
```

**`sepal`**

```ini
SEPAL_API_KEY=

# For tests
# SEPAL_SANDBOX=true
```

**`paystar`**

```ini
PAYSTAR_GATEWAY_ID=
PAYSTAR_SIGN_KEY=
```

**`bitpay`**

```ini
BITPAY_API_KEY=
```

**`shepa`**

```ini
SHEPA_API_KEY=

# For tests
# SHEPA_SANDBOX=true
```

**`parspal`**

```ini
PARSPAL_API_KEY=

# For tests
# PARSPAL_SANDBOX=true
```

**`irandargah`**

```ini
IRANDARGAH_TOKEN=

# For tests
# IRANDARGAH_SANDBOX=true
```

**`payfa`**

```ini
PAYFA_API_KEY=
```

**`sepordeh`**

```ini
SEPORDEH_MERCHANT_ID=

# For tests
# SEPORDEH_SANDBOX=true
```

<div dir="rtl">

**refresh token وندار** برای برگشت پول، استعلام و واریز لازم است و مراقبت می‌خواهد:

- اولین توکن را از پنل وندار بگیرید. وندار با هر استفاده آن را عوض می‌کند، پس بعد از بار اول، تازه‌ترین توکن فقط در cache است. از cacheی استفاده کنید که داده‌اش را نگه دارد و بین همه‌ی سرورهایتان مشترک باشد، مثل Redis.
- اگر ۱۰ روز استفاده نشود تمام می‌شود. روزی یک بار از scheduler [موجودی](#payouts-fa) را بپرسید تا هیچ‌وقت تمام نشود.
- اگر cache پاک شد، یک توکن تازه از پنل در `.env` بگذارید.

برگشت پول در وندار از کیف پول شما کم می‌شود، و اگر پاسخش گم شود نمی‌شود دوباره آن را پرسید. در این حالت برگشت `unknown` است، و قبل از فرستادن دوباره باید یک نفر پنل وندار را ببیند.

<a name="credit-fa"></a>

### سرویس‌های اعتباری

| اسم | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- |
| `digipay` | | ۳ دقیقه |
| `torobpay` | ۲۰٬۰۰۰ تا ۱۰۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `snapppay` | | |
| `azki` | | |
| `tara` | | |
| `bajet` | | |
| `vibe` | | |
| `etebarino` | | |

خط‌های درگاه خودتان را در `.env` بگذارید:

</div>

**`digipay`**

```ini
DIGIPAY_CLIENT_ID=
DIGIPAY_CLIENT_SECRET=
DIGIPAY_USERNAME=
DIGIPAY_PASSWORD=

# Optional: another address
# DIGIPAY_URL=https://api.mydigipay.com/digipay/api
```

**`torobpay`**

```ini
TOROBPAY_CLIENT_ID=
TOROBPAY_CLIENT_SECRET=
TOROBPAY_USERNAME=
TOROBPAY_PASSWORD=

# Optional: another address
# TOROBPAY_URL=https://cpg.torobpay.com
```

**`snapppay`**

```ini
SNAPPPAY_CLIENT_ID=
SNAPPPAY_CLIENT_SECRET=
SNAPPPAY_USERNAME=
SNAPPPAY_PASSWORD=

# Optional: another address
# SNAPPPAY_URL=https://api.snapppay.ir
```

**`azki`**

```ini
AZKI_MERCHANT_ID=
AZKI_KEY=

# Optional: another address
# AZKI_URL=https://api.azkivam.com
```

**`tara`**

```ini
TARA_USERNAME=
TARA_PASSWORD=

# Optional
# TARA_SERVICE_ID=101
# TARA_URL=https://pay.tara360.ir
```

**`bajet`**

```ini
BAJET_USERNAME=
BAJET_PASSWORD=
BAJET_TERMINAL_ID=

# Optional: another address
# BAJET_URL=https://jetpay.mybajet.ir
```

**`vibe`**

```ini
VIBE_API_KEY=
```

**`etebarino`**

```ini
ETEBARINO_MERCHANT_CODE=
ETEBARINO_TERMINAL_CODE=
ETEBARINO_USERNAME=
ETEBARINO_PASSWORD=
```

<div dir="rtl">

این که هر کدام چه چیزی از سفارش می‌خواهد در [خرید اقساطی](#bnpl-fa) آمده است.

<a name="sources-fa"></a>

### هر درگاه از روی چه نوشته شده است

| | |
| --- | --- |
| مستندات خودش | سامان، زرین‌پال، زیبال، جیبیت، وندار، پی‌پینگ، نکست‌پی، آقای پرداخت، نوینو، سپال، پی‌استار، شپا، پارس‌پال، ایران درگاه، سپرده، پاسارگاد، ایران‌کیش، آسان‌پرداخت، دیجی‌پی، ترب‌پی و ملت |
| کد پکیج‌های متن‌باز دیگری که با آن کار می‌کنند | پارسیان، سداد، سپهر، بیت‌پی، پی‌فا، اسنپ‌پی، ازکی‌وام، تارا، باجت، وایب و اعتبارینو |

ملت از روی راهنمای خود به‌پرداخت، نسخه‌ی ۱٫۲۹ از سال ۱۴۰۲، نوشته شده که یک پروژه‌ی متن‌باز دیگر نگهش داشته است. وضعیت پرداخت ایران‌کیش از روی سه پکیج متن‌باز است که با هم یکی‌اند. از گروه دوم مستندات کاملی پیدا نکردیم: بیشترشان آن را فقط به پذیرنده‌های خودشان می‌دهند. کدی که در آن‌ها نباشد `unknown_error` می‌آید. اگر مستندات را دارید یا فرقی دیدید، لطفاً [یک issue باز کنید](https://github.com/spirket/laravel-pardakht/issues).

آیدی‌پی و Pay.ir نیستند، چون پکیج‌های دیگر آن‌ها را حذف کرده‌اند.

<a name="several-fa"></a>

## چند درگاه هم‌زمان

همه‌ی درگاه‌هایی که تنظیم کرده‌اید با هم فعال‌اند و سفارش یکی را انتخاب می‌کند. برای حساب دوم از یک درگاه، اسم دیگری به آن بدهید. متغیرهایش با همان اسم شروع می‌شوند:

</div>

```go
pardakht.New(
	zarinpal.New(),                   // ZARINPAL_MERCHANT_ID
	&zarinpal.Gateway{Name: "shop2"}, // SHOP2_MERCHANT_ID
	torobpay.New(),                   // TOROBPAY_CLIENT_ID and the rest
)
```

```rust
PardakhtServiceProvider::new()
    .gateway(Zarinpal::default()) // ZARINPAL_MERCHANT_ID
    .gateway(Zarinpal { name: "shop2".into(), ..Default::default() }) // SHOP2_MERCHANT_ID
    .gateway(TorobPay::default()) // TOROBPAY_CLIENT_ID and the rest
```

```php
// config/pardakht.php, in gateways
'shop2' => [
    'driver' => Gateways\Zarinpal::class,
    'merchant_id' => env('SHOP2_MERCHANT_ID'),
],
```

<div dir="rtl">

سفارشی که درگاه ندارد به `PARDAKHT_GATEWAY` می‌رود، یا به اولین درگاه فهرست که مبلغ را بپذیرد. با `fallback`، اگر پرداخت شروع نشود درگاه بعدی امتحان می‌شود:

</div>

```go
pardakht.Order{
	// ...
	Gateway:  "shop2",
	Fallback: []string{"zarinpal"},
}
```

```rust
laravel_pardakht::Order {
    // ...
    gateway: "shop2".into(),
    fallback: vec!["zarinpal".into()],
    ..Default::default()
}
```

```php
new PaymentOrder(
    // ...
    gateway: 'shop2',
    fallback: ['zarinpal'],
);
```

<div dir="rtl">

این جایگزینی فقط برای شروع است که هنوز پولی جابه‌جا نشده. فیلد `gateway` پرداخت می‌گوید کدام درگاه آن را گرفت، و پرداختی که شروع شده هیچ‌وقت به درگاه دیگری نمی‌رود.

<a name="accounts-fa"></a>

### حساب‌ها از دیتابیس خودتان

به پکیج یک تابع بدهید که حساب‌هایتان را برگرداند، تا ادمین بتواند بدون تغییر `.env` و بدون restart آن‌ها را عوض کند:

</div>

```go
pardakht.New().GatewaysUsing(drivers.All(), func(ctx context.Context) ([]pardakht.GatewayAccount, error) {
	rows, err := model.Query[models.GatewayRow]().Get(ctx)
	if err != nil {
		return nil, err
	}
	accounts := make([]pardakht.GatewayAccount, len(rows))
	for i, row := range rows {
		accounts[i] = pardakht.GatewayAccount{
			Name:     row.Name,       // "zarinpal-main"
			Driver:   row.Driver,     // "zarinpal"
			Settings: row.Settings.V, // {"merchant_id": "..."}
			Active:   row.Active,
			Priority: row.Priority,             // the lowest number goes first
			Limit:    pardakht.Rial(row.Limit), // of one payment; zero is no limit
		}
	}

	return accounts, nil
})
```

```rust
PardakhtServiceProvider::new().gateways_using(async || {
    let rows = GatewayRow::query().get().await?;

    Ok(rows
        .into_iter()
        .map(|row| GatewayAccount {
            name: row.name,           // "zarinpal-main"
            driver: row.driver,       // "zarinpal"
            settings: row.settings.0, // {"merchant_id": "..."}
            active: row.active,
            priority: row.priority,             // the lowest number goes first
            limit: row.limit.map(Money::rial), // of one payment
        })
        .collect())
})
```

```php
// app/Providers/AppServiceProvider.php
public function boot(): void
{
    Pardakht::gatewaysUsing(fn () => GatewayRow::all()->map(fn (GatewayRow $row) => new GatewayAccount(
        name: $row->name,         // "zarinpal-main"
        driver: $row->driver,     // "zarinpal"
        settings: $row->settings, // ['merchant_id' => '...']
        active: $row->active,
        priority: $row->priority, // the lowest number goes first
        limit: $row->limit === null ? null : Money::rial($row->limit), // of one payment
    )));
}
```

<div dir="rtl">

این تابع در هر عملیات یک بار صدا زده می‌شود و جوابش هیچ‌وقت نگه داشته نمی‌شود. پس هر تغییری همان لحظه اثر می‌کند، زیر Octane و در queue worker هم. در Go تابع `drivers.All()` از `github.com/spirket/laravel-pardakht/drivers` می‌آید و همه‌ی درگاه‌ها را دارد.

- **`settings`** اسم متغیرهای درگاه را بدون بخش اول و با حروف کوچک دارد: `merchant_id` برای `ZARINPAL_MERCHANT_ID`. در PHP همان اسم‌های `config/pardakht.php` است. تنظیمی که نباشد هیچ‌وقت از `.env` پر نمی‌شود. این‌ها محرمانه‌اند، پس ستونش را رمزنگاری کنید.
- **سفارش** حساب را با `name` آن انتخاب می‌کند. اگر اسم یک driver مثل `zarinpal` را بدهید، یا درگاهی ندهید، سفارش به اولین حساب فعال به ترتیب `priority` می‌رود که مبلغ را بپذیرد. `PARDAKHT_GATEWAY` در این نقشی ندارد.
- **`limit`** بیشترین مبلغ یک پرداخت است. پرداخت بزرگ‌تر به حساب بعدی می‌رود.
- **حسابی که `active` نیست** پرداخت تازه نمی‌گیرد، ولی پرداخت‌های قبلی‌اش همچنان تأیید می‌شوند و پولشان برمی‌گردد. پس حساب را خاموش کنید و هیچ‌وقت پاکش نکنید، و اسمش را به حساب دیگری ندهید.
- **حسابی که تنظیم اشتباهی دارد** کنار گذاشته می‌شود و خطایش در لاگ می‌آید، و بقیه کار می‌کنند.
- **اگر هیچ حسابی نباشد،** درگاه‌های `.env` یا کد شما استفاده می‌شوند. پرداختی هم که با آن‌ها شروع شده بعداً تأیید می‌شود.
- اگر تابع خطا بدهد، چیزی فرستاده نمی‌شود. شروع شکست می‌خورد و تأیید `unknown` می‌شود، تا job شما دوباره امتحانش کند.

<a name="checkout-fa"></a>

## صفحه‌ی انتخاب درگاه

`Available` درگاه‌هایی را برمی‌گرداند که این مبلغ را می‌پذیرند، تا مشتری انتخاب کند. درگاه‌هایی با محدوده‌ی دیگر را کنار می‌گذارد، از ترب‌پی و اسنپ‌پی می‌پرسد که این مبلغ را قبول می‌کنند یا نه، و برای پاسخ بیشتر از ۵ ثانیه صبر نمی‌کند:

</div>

```go
for _, gateway := range pardakht.Available(r, pardakht.Toman(250_000)) {
	fmt.Println(gateway.Name, gateway.Title, gateway.Kind, gateway.Note.Title)
	// torobpay ترب‌پی pay_later ۴ قسط ماهانه
}
```

```rust
for gateway in laravel_pardakht::available(Money::toman(250_000)).await? {
    let note = gateway.note.map(|note| note.title).unwrap_or_default();
    println!("{} {} {:?} {note}", gateway.name, gateway.title, gateway.kind);
}
```

```php
foreach (Pardakht::available(Money::toman(250_000)) as $gateway) {
    echo $gateway->name, $gateway->title, $gateway->kind->value, $gateway->note?->title;
}
```

<div dir="rtl">

`Gateways`، `gateways` و `Pardakht::gateways()` همه را بدون پرسیدن از کسی برمی‌گردانند. اگر از یک درگاه چند [حساب](#accounts-fa) داشته باشید، `Available` فقط اولین حسابی را برمی‌گرداند که مبلغ را می‌پذیرد.

<a name="payer-fa"></a>

## چه کسی باید پرداخت کند

کیف پول، صرافی یا وام‌دهنده باید بداند که پول از حساب خود مشتری آمده است. به سفارش یک `payer` بدهید و هر چه از او می‌دانید پر کنید: کد ملی، موبایل، یا کارت‌هایی که اجازه‌ی پرداخت دارند:

</div>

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

<div dir="rtl">

هر درگاه این‌ها را در فیلدهای خودش می‌گیرد. `customer` که خریدار است چیز دیگری است: درگاه‌ها فقط صفحه‌شان را با آن پر می‌کنند.

### هر درگاه چه چیزی را اجرا می‌کند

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

</div>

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

<div dir="rtl">

### تأیید چه می‌گوید

</div>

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

<div dir="rtl">

| `payer_matched` | |
| --- | --- |
| `yes` | درگاه از پرداخت‌کننده مطمئن شده، یا هش کارت یکی از کارت‌های مجاز است |
| `no` | کارت دیگری پرداخت کرده است |
| `unknown` | درگاه چیزی از آن را اجرا نمی‌کند، و شماره‌ی پنهان کارت هم خلافش را نمی‌گوید |

- **پرداختی که `no` دارد همچنان پرداخت‌شده است.** پول نزد شماست. سفارش را تحویل ندهید و پول را با `reverse` یا `refund` برگردانید.
- **`yes` درباره‌ی چیزهایی است که در `payer.enforced` آمده‌اند.** اگر آنجا `card` یا `cards` باشد، فقط کارت مقایسه شده است، نه کد ملی.
- درگاهی که قبل از گرفتن پول بفهمد کارت مال کس دیگری است خطای `payer_mismatch` می‌دهد و پرداخت `failed` می‌شود.
- پرداخت هیچ‌وقت کد ملی یا شماره‌ی کامل کارت را نگه نمی‌دارد. هش SHA-256 کارت‌های مجاز را با رقم‌های اول و آخرشان دارد، و از روی این دو می‌شود شماره را پیدا کرد. پس ستون پرداخت را خصوصی نگه دارید و کل پرداخت را هیچ‌وقت به مرورگر نفرستید.

<a name="bnpl-fa"></a>

## خرید اقساطی

سرویس اعتباری هم درگاهی مثل بقیه است و فقط اطلاعات بیشتری از سفارش می‌خواهد. جمع کالاها، مالیات و ارسال، منهای تخفیف، باید برابر مبلغ باشد. پکیج این را قبل از فرستادن درخواست بررسی می‌کند.

### سفارش

</div>

```go
pardakht.Order{
	ID:          rand.Text(),
	Amount:      pardakht.Toman(275_000), // 2 × 120,000 + 50,000 shipping - 15,000 discount
	CallbackURL: back,
	Gateway:     "torobpay",
	Customer: pardakht.Customer{
		Name: "سارا احمدی", Mobile: "09121234567",
		Province: "تهران", City: "تهران", Address: "خیابان ولیعصر، پلاک ۱", PostalCode: "1234567890",
	},
	Items: []pardakht.Item{
		{ID: "p1", Name: "کفش", Category: "پوشاک", Brand: "نایکی", Price: pardakht.Toman(120_000), Count: 2},
	},
	Shipping: pardakht.Toman(50_000),
	Discount: pardakht.Toman(15_000),
}
```

```rust
laravel_pardakht::Order {
    id: Uuid::now_v7().to_string(),
    amount: Money::toman(275_000), // 2 × 120,000 + 50,000 shipping - 15,000 discount
    callback_url: back,
    gateway: "torobpay".into(),
    customer: Customer {
        name: "سارا احمدی".into(),
        mobile: "09121234567".into(),
        province: "تهران".into(),
        city: "تهران".into(),
        address: "خیابان ولیعصر، پلاک ۱".into(),
        postal_code: "1234567890".into(),
        ..Default::default()
    },
    items: vec![Item {
        id: "p1".into(),
        name: "کفش".into(),
        category: "پوشاک".into(),
        brand: "نایکی".into(),
        price: Money::toman(120_000),
        count: 2,
        ..Default::default()
    }],
    shipping: Money::toman(50_000),
    discount: Money::toman(15_000),
    ..Default::default()
}
```

```php
new PaymentOrder(
    id: (string) Str::ulid(),
    amount: Money::toman(275_000), // 2 × 120,000 + 50,000 shipping - 15,000 discount
    callbackUrl: $back,
    gateway: 'torobpay',
    customer: new Customer(
        name: 'سارا احمدی', mobile: '09121234567',
        province: 'تهران', city: 'تهران', address: 'خیابان ولیعصر، پلاک ۱', postalCode: '1234567890',
    ),
    items: [
        new Item('p1', 'کفش', Money::toman(120_000), 2, category: 'پوشاک', brand: 'نایکی'),
    ],
    shipping: Money::toman(50_000),
    discount: Money::toman(15_000),
);
```

<div dir="rtl">

### هر سرویس چه می‌خواهد

- **ترب‌پی** کالاها و همه‌ی مشخصات مشتری به‌جز ایمیل را می‌خواهد.
- **اسنپ‌پی** کالاها و شماره‌ی موبایل را می‌خواهد. شناسه‌ی سفارش باید ۵ تا ۱۰ رقم باشد یا یک حرف داشته باشد.
- **ازکی‌وام** و **تارا** کالاها و شماره‌ی موبایل را می‌خواهند. تارا آی‌پی مشتری را هم می‌خواهد که در `extra` سفارش با اسم `ip` می‌رود.
- **وایب** و **اعتبارینو** کالاها را می‌خواهند. در اعتبارینو، `category` هر کالا همان گروه کالایی است که به فروشگاه شما داده است.
- **باجت** می‌تواند `nationalId` مشتری و `basketItems` را در `extra` بگیرد.
- **دیجی‌پی** فقط شماره‌ی موبایل را می‌خواهد، و برای خرید اقساطی کالاها را هم. هر کالا می‌تواند `kind` داشته باشد که دیجی‌پی از آن استفاده می‌کند: بادوام، مصرفی، خدمات یا نیمه‌بادوام.

### بعد از پرداخت

- **ترب‌پی و اسنپ‌پی** بعد از تأیید وضعیت `verified` می‌دهند و تسویه آن را `paid` می‌کند. ترب‌پی بعد از ۱۰ دقیقه خودش تسویه می‌کند.
- **اسنپ‌پی** لغو (reverse) را قبل از تسویه و برگشت پول (refund) را بعد از آن دارد. برای برگشت بخشی از پول، کالاهای باقی‌مانده را با update بفرستید.
- **دیجی‌پی** برای خرید اعتباری لازم دارد که وقتی کالا به مشتری رسید deliver را صدا بزنید. خریدی که تا ۳ دقیقه تأیید نشود به مشتری برمی‌گردد.

<a name="refund-fa"></a>

## برگشت پول و کارهای دیگر

به هر برگشت یک شناسه از خودتان بدهید و آن را مثل پرداخت ذخیره کنید:

</div>

```go
refund, err := pardakht.RefundPayment(ctx, payment, pardakht.Refund{ID: "r-1001", Amount: pardakht.Toman(50_000)})
// Save the refund. Later, for one that is StatusRefundPending or StatusUnknown:
refund, err = pardakht.RefundStatus(ctx, payment, refund)
```

```rust
let refund = laravel_pardakht::refund(
    &payment,
    Refund { id: "r-1001".into(), amount: Money::toman(50_000), ..Default::default() },
)
.await?;
// Save the refund. Later, for one that is RefundPending or Unknown:
let refund = laravel_pardakht::refund_status(&payment, refund).await?;
```

```php
$refund = Pardakht::refund($payment, new Refund('r-1001', Money::toman(50_000)));
// Save $refund->toArray(). Later, for one that is RefundPending or Unknown:
$refund = Pardakht::refundStatus($payment, $refund);
```

<div dir="rtl">

برگشت پول معمولاً مدتی `refund_pending` می‌ماند. اگر پاسخ آن گم شد، اول وضعیتش را بپرسید. بعد از `refund_not_found` یعنی درخواست اصلاً نرسیده و می‌توانید دوباره بفرستید.

کارهای دیگر، برای [درگاه‌هایی که آن‌ها را دارند](#gateways-fa):

</div>

```go
payment, err := pardakht.Reverse(ctx, payment)
err = pardakht.Deliver(ctx, payment, pardakht.Delivery{Invoice: "INV-1", Products: []string{"کفش"}})
payment, err = pardakht.Update(ctx, payment, smallerOrder)
payment, err = pardakht.PaymentStatus(ctx, payment)
```

```rust
let payment = reverse(&payment).await?;
deliver(&payment, Delivery { invoice: "INV-1".into(), at: SystemTime::now(), products: vec!["کفش".into()] }).await?;
let payment = update(&payment, smaller_order).await?;
let payment = status(&payment).await?;
```

```php
$payment = Pardakht::reverse($payment);
Pardakht::deliver($payment, new Delivery('INV-1', ['کفش']));
$payment = Pardakht::update($payment, $smallerOrder);
$payment = Pardakht::status($payment);
```

<div dir="rtl">

| | |
| --- | --- |
| Reverse | کل پرداخت را قبل از تسویه‌ی بانک لغو می‌کند |
| Deliver | به سرویس اعتباری می‌گوید که کالا به مشتری رسیده است |
| Update | بعد از مرجوعی، پرداخت اعتباری را به کالاهای باقی‌مانده کم می‌کند |
| Status | وضعیت پرداخت را می‌پرسد و چیزی را عوض نمی‌کند. پرداختی که هنوز تأیید نشده اینجا `pending` است، حتی اگر مشتری پول داده باشد |

<a name="inquiries-fa"></a>

## استعلام

وندار، جیبیت و نکست‌پی می‌گویند یک کارت یا شبا مال کیست، و چیزی که یک نفر به شما داده مال خودش است یا نه. وندار و جیبیت اتباع خارجی و شرکت‌ها را هم می‌شناسند. همه برای هر استعلام کارمزد می‌گیرند، پس جواب را نگه دارید.

### روشن کردن

</div>

```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```

<div dir="rtl">

این تنظیمات از تنظیمات پرداخت جدا هستند و می‌توانید فقط یکی را داشته باشید. شرکتی که تنظیمات پرداخت ندارد در صفحه‌ی انتخاب درگاه نمی‌آید و هیچ‌وقت درگاه پیش‌فرض نمی‌شود. قبل از استفاده، بخش [refresh token وندار](#facilitators-fa) را بخوانید.

### پرسیدن

</div>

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

<div dir="rtl">

تاریخ‌ها شمسی‌اند. فاصله، خط تیره و اسلش در کارت، شبا و تاریخ اشکالی ندارد.

- **عکس‌ها** به شکل data URL می‌آیند و `<img>` همان را نشان می‌دهد. عکسی که ثبت احوال ندارد خالی است، و اگر هیچ عکسی نباشد خطا `not_found` است.
- **صاحبان امضا** متن ثبتی را دارد که می‌گوید امضای چه کسانی شرکت را متعهد می‌کند، و اعضای هیئت مدیره را. دوره‌ی یک عضو ممکن است تمام شده باشد، پس تاریخ پایان را نگاه کنید.
- تاریخ‌های پاسخ اتباع و شرکت‌ها همان‌طور است که شرکت می‌نویسد. تاریخ‌های وندار برای اتباع و هیئت مدیره میلادی است.

### هر کدام چه دارد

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

نکست‌پی پاسخ کامل را فقط برای مشخصات صاحب کد ملی مستند کرده است. فیلدهای پاسخ کارت و شاهکار را از یک پکیج متن‌باز دیگر گرفته‌ایم. نکست‌پی استعلام شبا هم دارد، ولی فیلدهای پاسخش را نمی‌دانیم.

ترکیبی که شرکت ندارد خطای `unsupported` می‌دهد. اسم‌ها از ۸۰ درصد شباهت به بالا یکی حساب می‌شوند، و `similarity` خود عدد را دارد تا خودتان هم بتوانید تصمیم بگیرید.

### وقتی چیزی پیدا نشود

شماره‌ای که شرکت آن را نمی‌شناسد خطای `not_found` می‌دهد. دو چیزی که مال یک نفر نیستند خطا نیستند: `matched` برابر false است. اگر حساب شما نزد شرکت پول کافی نداشته باشد خطا `insufficient_balance` است. خطای استعلام وضعیت ندارد، چون پرداختی در کار نیست.

چیزی که می‌پرسید و جوابی که می‌گیرید هویت یک نفر را نشان می‌دهد، پس هیچ‌کدام در لاگ نمی‌آید. رویداد هم ندارد.

<a name="payouts-fa"></a>

## واریز به شبا

واریز پول را از حساب شما نزد وندار، جیبیت یا نکست‌پی به هر شبایی می‌فرستد، مثلاً به یک فروشنده. آقای پرداخت فقط به شباهایی می‌فرستد که در پنلش ثبت کرده‌اید.

### روشن کردن

</div>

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

<div dir="rtl">

قبل از استفاده، بخش [refresh token وندار](#facilitators-fa) را بخوانید. جیبیت برای مبلغ‌های بزرگ‌تر ممکن است آی‌پی سرورتان را بخواهد. بدون `JIBIT_PAYOUT_IBAN`، موجودی خطای `unsupported` می‌دهد. آقای پرداخت `AQAYEPARDAKHT_PIN` را هم می‌خواهد.

### فرستادن پول

</div>

```go
payout, err := pardakht.SendPayout(ctx, pardakht.Payout{
	ID:      rand.Text(), // a new one for each payout, also after one that failed
	Gateway: "vandar",
	Amount:  pardakht.Toman(500_000),
	IBAN:    "IR040620000000203505282003",
	Reason:  "GDDS",
})
// Save the payout, also when there is an error.
```

```rust
let result = send_payout(Payout {
    id: Uuid::now_v7().to_string(), // a new one for each payout, also after one that failed
    gateway: "vandar".into(),
    amount: Money::toman(500_000),
    iban: "IR040620000000203505282003".into(),
    reason: "GDDS".into(),
    ..Default::default()
})
.await;
// Save the payout, also when there is an error: it is in error.payout.
```

```php
try {
    $payout = Pardakht::sendPayout(new Payout(
        id: (string) Str::ulid(), // a new one for each payout, also after one that failed
        gateway: 'vandar',
        amount: Money::toman(500_000),
        iban: 'IR040620000000203505282003',
        reason: 'GDDS',
    ));
} catch (PaymentException $e) {
    $payout = $e->payout;
}
// Save it: a JSON column with the cast Payout::class keeps it.
```

<div dir="rtl">

هر شرکت چیزی مخصوص خودش می‌خواهد:

- **وندار** `reason` را حتماً می‌خواهد، که یکی از کدهای بانک مرکزی است، مثل `GDDS`. مبلغ باید تومان کامل باشد.
- **جیبیت** یکی از نام‌های خودش را در `reason` می‌گیرد، و می‌تواند خالی باشد.
- **نکست‌پی** اسم صاحب حساب را حتماً می‌خواهد. آن را با کلید `name` در `extra` واریز بگذارید. شناسه فقط می‌تواند حروف انگلیسی، رقم، `-` و `_` داشته باشد. کارمزد از موجودی شما کم می‌شود، پس کل مبلغ می‌رسد.
- **آقای پرداخت** مبلغ را به تومان کامل و از ۵٬۰۰۰ تومان می‌گیرد.

### پول کجاست

بانک‌ها پول را در چند نوبت در روز جابه‌جا می‌کنند، پس واریز مدتی `pending` می‌ماند. وضعیتش را از یک job بپرسید:

</div>

```go
payout, err = pardakht.PayoutStatus(ctx, payout)
payout, err = pardakht.CancelPayout(ctx, payout) // only at Vandar, before the bank starts
balance, err := pardakht.BalanceOf(ctx, "vandar")
```

```rust
let payout = payout_status(&payout).await?;
let payout = cancel_payout(&payout).await?; // only at Vandar, before the bank starts
let balance = balance_of("vandar").await?;
```

```php
$payout = Pardakht::payoutStatus($payout);
$payout = Pardakht::cancelPayout($payout); // only at Vandar, before the bank starts
$balance = Pardakht::balanceOf('vandar');
```

<div dir="rtl">

| | |
| --- | --- |
| `pending` | در راه است |
| `paid` | رسید. بانک هنوز ممکن است آن را پس بفرستد، مثلاً از یک حساب بسته، و آن‌وقت `failed` می‌شود |
| `canceled` | خودتان آن را پس گرفتید |
| `failed` | فرستاده نشد، یا برگشت |
| `unknown` | پاسخ گم شد، یا فقط بخشی از آن رسید |

دو تا از آن‌ها کمتر توضیح می‌دهند:

- **نکست‌پی** فقط وضعیت واریزی را توضیح داده که رسیده است. تا آن موقع پرسیدن وضعیت خطای `unknown_result` می‌دهد، کلمه‌ی خود نکست‌پی در `bank_code` است، و وضعیت قبلی واریز سر جایش می‌ماند. اگر بیشتر از یکی دو روز همین‌طور ماند، پنل نکست‌پی را ببینید.
- **آقای پرداخت** شناسه‌ی شما را نمی‌گیرد. اگر پاسخ یک واریز گم شود نمی‌شود آن را پرسید، و قبل از فرستادن دوباره باید یک نفر پنلش را ببیند.

### وقتی پاسخ گم شود

بعد از `unknown` هیچ‌وقت اول پول را دوباره نفرستید. چند دقیقه صبر کنید و وضعیت را بپرسید. اگر `failed` یا `canceled` بود، یک واریز با شناسه‌ی جدید بفرستید. اگر `unknown` ماند، یک نفر باید پنل شرکت را ببیند.

واریزی که `tracking_code` دارد یا `pending` نیست هیچ‌وقت دو بار فرستاده نمی‌شود و خطای `invalid_state` می‌دهد. واریزها در جدول‌های پکیج نیستند، پس خودتان ذخیره‌شان کنید. هر عملیات واریز رویداد خودش را دارد: در Go `PayoutEvent`، و در Rust و PHP `PayoutFinished`.

<a name="statuses-fa"></a>

## وضعیت‌ها

| | | چه کار کنید |
| --- | --- | --- |
| `pending` | مشتری هنوز برنگشته است | صبر کنید، یا از یک job تأیید کنید |
| `verified` | پول قطعی است و تسویه مانده | تسویه کنید |
| `paid` | تمام شد | سفارش را تحویل دهید |
| `canceled` | مشتری منصرف شد | پیشنهاد تلاش دوباره |
| `failed` | پرداخت نشد | پیشنهاد تلاش دوباره |
| `unknown` | پاسخ گم شد | نه بگویید شد و نه بگویید نشد، و [دوباره تأیید کنید](#lost-fa) |
| `reversed` | لغو شد | |
| `refund_pending` | درگاه درخواست برگشت را گرفت | بعداً وضعیتش را بپرسید |
| `refunded` | پول به مشتری برگشت | |

`payment.Paid()`، `payment.paid()` و `$payment->paid()` برای `verified` و `paid` درست‌اند.

<a name="errors-fa"></a>

## خطاها

همه‌ی کارها یک نوع خطا می‌دهند:

</div>

```go
payment, err := pardakht.Verify(ctx, payment, callback)
if failed, ok := errors.AsType[*pardakht.Error](err); ok {
	failed.Code        // pardakht.InvalidIP
	failed.Status      // where the payment stands now; payment.Status is the same
	failed.BankCode    // "-62", the gateway's own code
	failed.BankMessage // the gateway's own words
}
```

```rust
if let Err(error) = verify(&payment, callback).await {
    error.code; // Code::InvalidIp
    error.status; // where the payment stands now; error.payment has all of it
    error.bank_code; // "-62", the gateway's own code
    error.bank_message; // the gateway's own words
}
```

```php
try {
    $payment = Pardakht::verify($payment, $request);
} catch (PaymentException $e) {
    $e->reason;      // Code::InvalidIp
    $e->status;      // where the payment stands now; $e->payment has all of it
    $e->bankCode;    // "-62", the gateway's own code
    $e->bankMessage; // the gateway's own words
}
```

<div dir="rtl">

| کد | |
| --- | --- |
| `invalid_ip`، `invalid_merchant`، `invalid_merchant_or_ip`، `invalid_credentials`، `merchant_inactive`، `not_allowed`، `invalid_callback_url` | **حساب یا تنظیمات شما.** یک نفر باید درستش کند |
| `invalid_request`، `amount_out_of_range`، `duplicate_order`، `too_many_requests`، `unsupported` | **درخواست.** پولی کم نشده است |
| `canceled`، `not_paid`، `payer_mismatch`، `customer_not_eligible` | **مشتری** پرداخت نکرد، کارتش مال [پرداخت‌کننده](#payer-fa) نبود، یا سرویس اعتباری او را نپذیرفت |
| `payment_not_found`، `callback_mismatch`، `amount_mismatch`، `verify_expired`، `invalid_state`، `in_progress` | **پرداخت** این کار را نمی‌تواند، یا الان نمی‌تواند. بعد از `verify_expired` پول به مشتری برمی‌گردد |
| `refund_not_allowed`، `refund_expired`، `refund_exceeds_payment`، `refund_not_found`، `refund_failed` | **برگشت پول** |
| `not_found`، `insufficient_balance` | **استعلام یا واریز.** شرکت چیزی با این شماره ندارد، یا حساب شما نزد آن پول کافی ندارد |
| `gateway_error`، `gateway_unreachable`، `unknown_result`، `unknown_error` | **درگاه.** بعد از `gateway_unreachable` چیزی عوض نشده است. بعد از بقیه شاید شده باشد |

کدی که نمی‌شناسیم `unknown_error` است، همراه کد و پیام بانک. پکیج هیچ‌وقت حدس نمی‌زند.

<a name="lost-fa"></a>

## پاسخ گم‌شده

اگر تأیید پاسخی نداشته باشد، شاید پول جابه‌جا شده باشد. پس وضعیت `unknown` است، نه `failed`. یک job بگذارید که هر چند دقیقه پرداخت‌های `pending` و `unknown` را دوباره تأیید کند:

</div>

```go
// Every few minutes, for the payments that are pending or unknown:
payment, err := pardakht.Verify(ctx, order.Payment.V, nil)
```

```rust
// Every few minutes, for the payments that are pending or unknown:
let result = verify(&payment, None).await;
```

```php
// Every few minutes, for the payments that are pending or unknown:
$payment = Pardakht::verify($order->payment, null);
```

<div dir="rtl">

تکرارش بی‌خطر است. هر جا که تأیید دوم در درگاه خطا باشد، پکیج اول وضعیت را می‌پرسد. بعد از حدود یک ساعت تکرار را تمام کنید و هر چه هنوز `unknown` است را یک نفر بررسی کند. پرداختی که مشتری‌اش برنگشته، تا پایان مهلتش `in_progress` می‌ماند.

سامان، ملت، ایران‌کیش، سپهر، پی‌پینگ، پی‌استار، بیت‌پی، پارس‌پال، سپرده، دیجی‌پی و اعتبارینو بدون callback تأیید نمی‌شوند، چون شماره‌ای که لازم دارند فقط در callback است. پرداختی را که تأییدِ ناموفق برمی‌گرداند مثل نمونه‌ی بالا ذخیره کنید تا job بتواند کار را تمام کند. در ایران‌کیش، پرسیدن وضعیت هم آن شماره را می‌آورد.

<a name="logs-fa"></a>

## لاگ

هر callback، درخواست و عملیات یک خط است، با فیلدهای جدا:

</div>

```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```

<div dir="rtl">

- `unknown` سطح error دارد، مشکل حساب یا درخواست شما warning است، و مشتری‌ای که پرداخت نکرده فقط info است.
- `PARDAKHT_LOG_BODIES=true` متن درخواست و پاسخ را هم اضافه می‌کند.
- کلید، توکن، رمز، آدرس و اسم هیچ‌وقت در لاگ نیستند. از شماره‌ی کارت و موبایل فقط رقم‌های اول و آخر می‌ماند.
- در PHP، `PARDAKHT_LOG_CHANNEL` خط‌ها را به یک کانال جدا می‌فرستد.

<a name="events-fa"></a>

## رویدادها

هر عملیات، موفق یا ناموفق، با یک رویداد تمام می‌شود. رویداد نوع عملیات، پرداخت، برگشت پول، خطا و مدت آن را دارد:

</div>

```go
func RecordPayment(ctx context.Context, e pardakht.Event) error {
	if e.Operation == pardakht.OpVerify && e.Err == nil {
		// e.Payment is paid.
	}

	return nil
}

laravel.Listen(RecordPayment)
```

```rust
use laravel::event::{Event, listener};
use laravel_pardakht::{Operation, OperationFinished};

#[listener]
pub async fn record_payment(event: Event<OperationFinished>) {
    if event.operation == Operation::Verify && event.error.is_none() {
        // event.payment is paid.
    }
}
```

```php
Event::listen(function (OperationFinished $event) {
    if ($event->operation === Operation::Verify && $event->error === null) {
        // $event->payment is paid.
    }
});
```

<div dir="rtl">

اگر listener خطا بدهد، خطا در لاگ می‌آید و پرداخت خراب نمی‌شود.

<a name="store-fa"></a>

## ذخیره‌ی پرداخت‌ها

با `PARDAKHT_STORE=true` پکیج هر پرداخت را در `pardakht_payments` و هر عملیات را با کد بانک در `pardakht_events` نگه می‌دارد. در Rust این feature را هم اضافه کنید: `cargo add laravel-pardakht --features store`.

پکیج هیچ‌وقت خودش جدولی نمی‌سازد. migration آن را به برنامه‌ی خودتان کپی کنید، که آنجا می‌توانید تغییرش هم بدهید، و `migrate` را اجرا کنید:

</div>

| | |
| --- | --- |
| **Go** | `laravel pardakht:publish migrations` |
| **Rust** | `laravel pardakht:publish migrations` |
| **PHP** | `php artisan vendor:publish --tag=pardakht-migrations` |

<div dir="rtl">

در Go خطی را که دستور نشان می‌دهد به `All` در `database/migrations/migrations.go` اضافه کنید. در Rust برنامه را دوباره build کنید. فایلی که از قبل باشد عوض نمی‌شود.

</div>

```go
payment, err := pardakht.Find(ctx, id)
events, err := pardakht.History(ctx, id)
```

```rust
let payment = laravel_pardakht::find(&id).await?;
let events = laravel_pardakht::history(&id).await?;
```

```php
$payment = Pardakht::find($id);
$events = Pardakht::history($id);
```

<div dir="rtl">

این برای پشتیبانی و گزارش است و اجباری نیست. رویدادها به ترتیب می‌گویند چه بر سر یک پرداخت آمده است.

<a name="fake-fa"></a>

## توسعه و تست

درگاه `fake` بدون بانک پرداخت می‌کند. مشتری مستقیم برمی‌گردد و پرداخت `paid` می‌شود، و اگر سفارش پرداخت‌کننده داشته باشد به اسم او. در محیط production کار نمی‌کند.

</div>

| | |
| --- | --- |
| **Go** | `fake.New()`, `github.com/spirket/laravel-pardakht/fake` |
| **Rust** | `gateways::Fake::default()` |
| **PHP** | `PARDAKHT_FAKE=true` |

<div dir="rtl">

برای دیدن رفتار برنامه با خطا، یک کد به آن بدهید تا هر تأیید با همان کد شکست بخورد:

</div>

| | |
| --- | --- |
| **Go** | `&fake.Gateway{Fails: pardakht.UnknownResult}` |
| **Rust** | `Fake { fails: Some(Code::UnknownResult), ..Default::default() }` |
| **PHP** | `config(['pardakht.gateways.fake.fails' => Code::UnknownResult])` |

<div dir="rtl">

درخواست‌ها از HTTP client خود لاراول می‌روند، پس fake آن هم کار می‌کند.

<a name="own-fa"></a>

## درگاه دلخواه

یک درگاه `info`، `start` و `verify` لازم دارد و فقط با بانک خودش حرف می‌زند. قفل، لاگ، رویداد و وضعیت‌ها با پکیج است.

### نوشتن درگاه

</div>

```go
type MyBank struct{ Terminal string }

func (b *MyBank) Info() pardakht.Info {
	return pardakht.Info{Name: "mybank", Title: "بانک من", Kind: pardakht.Bank}
}

func (b *MyBank) Configure(env *config.Env) error {
	b.Terminal = env.Require("MYBANK_TERMINAL")

	return nil
}

func (b *MyBank) Start(ctx context.Context, order pardakht.Order) (pardakht.Payment, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{
		URL:  "https://mybank.example/token",
		JSON: map[string]any{"terminal": b.Terminal, "amount": order.Amount, "callback": order.CallbackURL},
	})
	if err != nil {
		return pardakht.Payment{}, err
	}
	if code := res.Text("code"); code != "0" {
		return pardakht.Payment{}, res.Fail(codes, code, res.Text("message"))
	}

	return pardakht.Payment{
		Token:       res.Text("token"),
		RedirectURL: "https://mybank.example/pay/" + res.Text("token"),
	}, nil
}

func (b *MyBank) Verify(ctx context.Context, payment pardakht.Payment, callback url.Values) (pardakht.Payment, error) {
	// ...
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

var codes = map[string]pardakht.Code{"17": pardakht.Canceled, "51": pardakht.InvalidIP}
```

```rust
#[derive(Default)]
pub struct MyBank {
    terminal: String,
}

#[async_trait]
impl Gateway for MyBank {
    fn info(&self) -> Info {
        Info::new("", "mybank", "بانک من", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        setting(&mut self.terminal, env, "mybank", "TERMINAL"); // MYBANK_TERMINAL
        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({ "terminal": self.terminal, "amount": order.amount, "callback": order.callback_url });
        let res = client.send(Request::post("https://mybank.example/token").json(body)).await?;
        let bank_code = res.text(["code"]);
        if bank_code != "0" {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["message"])));
        }
        payment.token = res.text(["token"]);
        payment.redirect_url = format!("https://mybank.example/pay/{}", payment.token);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        // ...
        payment.status = Status::Paid;

        Ok(())
    }
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "17" => Code::Canceled,
        "51" => Code::InvalidIp,
        _ => return None,
    })
}
```

```php
use Negahi\Pardakht\Gateways\Driver;

final class MyBank extends Driver
{
    public const REQUIRED = ['terminal'];

    private const CODES = [17 => Code::Canceled, 51 => Code::InvalidIp];

    public function info(): Info
    {
        return new Info($this->name, 'بانک من', Kind::Bank);
    }

    public function start(Order $order, Payment $payment): void
    {
        $res = $this->client->send('https://mybank.example/token', [
            'terminal' => $this->setting('terminal'),
            'amount' => $order->amount->rials,
            'callback' => $order->callbackUrl,
        ]);
        if ($res->text('code') !== '0') {
            throw $res->failure(self::CODES, $res->text('code'), $res->text('message'));
        }
        $payment->token = $res->text('token');
        $payment->redirectUrl = "https://mybank.example/pay/$payment->token";
    }

    public function verify(Payment $payment, ?Callback $callback): void
    {
        // ...
        $payment->status = Status::Paid;
    }
}
```

<div dir="rtl">

### روشن کردن

در Go و Rust آن را به فهرست اضافه کنید. در PHP یک ورودی به `gateways` در `config/pardakht.php` اضافه کنید که `driver` آن همین کلاس باشد. درگاه وقتی فعال است که تنظیمات `REQUIRED` مقدار داشته باشند.

برای [حساب‌های دیتابیس](#accounts-fa)، در Go آن را به map تابع `drivers.All()` اضافه کنید، و در Rust با `.driver("mybank", |name| MyBank { name, ..Default::default() })` که `info` هم باید همان اسم را برگرداند. در PHP، `driver` حساب همان کلاس است.

### امکانات بیشتر

برای برگشت پول، لغو، وضعیت، استعلام و واریز، در Go و PHP یک interface جدا هست و در Rust یک متد روی همان trait. اگر بانک فرم `POST` بخواهد، `redirect_fields` را پر کنید تا `redirect` صفحه‌اش را بسازد. درگاهی که [پرداخت‌کننده](#payer-fa) را بررسی می‌کند آن را در `payer_checks` از `info` می‌گوید.

<a name="settings-fa"></a>

## تنظیمات

| متغیر | پیش‌فرض | |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | اولین درگاهی که مبلغ را می‌پذیرد | درگاه سفارشی که درگاه ندارد |
| `PARDAKHT_TIMEOUT` | `30` | حداکثر ثانیه برای هر درخواست |
| `PARDAKHT_LOG_BODIES` | `false` | متن درخواست و پاسخ را به لاگ اضافه می‌کند |
| `PARDAKHT_STORE` | `false` | پرداخت‌ها و رویدادها را در [دو جدول](#store-fa) نگه می‌دارد |
| `PARDAKHT_FAKE` | `false` | در PHP درگاه `fake` را روشن می‌کند |
| `PARDAKHT_LOG_CHANNEL` | کانال لاراول | در PHP کانال لاگ |
| `PARDAKHT_CACHE_STORE` | cache لاراول | در PHP محل cache |

در PHP فایل config را با `php artisan vendor:publish --tag=pardakht-config` بگیرید. درگاه‌های [دیتابیس خودتان](#accounts-fa) قبل از درگاه‌های تنظیمات می‌آیند.

<a name="live-fa"></a>

## قبل از استفاده‌ی واقعی

1. یک مبلغ کوچک را با کارت واقعی پرداخت کنید و آن را در پنل درگاه ببینید.
2. یک پرداخت را لغو کنید، و callback یک پرداخت موفق را دو بار باز کنید.
3. IP سرور و دامنه‌تان را در پنل درگاه ثبت کنید.
4. اگر چند سرور دارید، از یک cache مشترک مثل Redis استفاده کنید. پکیج قفل‌ها و توکن‌ها را آنجا نگه می‌دارد.
5. [job](#lost-fa) پرداخت‌های `pending` و `unknown` را راه بیندازید.
6. اگر پاسخ یک درگاه با مستنداتش فرق داشت، لطفاً با خط لاگ آن [یک issue باز کنید](https://github.com/spirket/laravel-pardakht/issues).

## مجوز

[MIT](LICENSE)

</div>
