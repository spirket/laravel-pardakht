<div dir="rtl">

# اتصال درگاه پرداخت و خرید اقساطی به لاراول | Laravel Pardakht

با پکیج Laravel Pardakht می‌توانید فروشگاه لاراولی را از طریق یک API به ۲۴ درگاه پرداخت ایرانی و ۸ سرویس خرید اقساطی (BNPL) وصل کنید. همه‌ی درگاه‌ها یک نوع سفارش می‌گیرند و یک نوع پرداخت برمی‌گردانند، بنابراین با تغییر درگاه، کد شما تغییر نمی‌کند. این پکیج با [Laravel برای PHP](https://github.com/laravel/framework) نسخه‌های ۱۰ تا ۱۳، [Laravel Go](https://github.com/laravel/go-framework) و [Laravel Rust](https://github.com/laravel/rust-framework) کار می‌کند. [English](README.md)

ملت، سامان، سداد، پارسیان، پاسارگاد، زرین‌پال، زیبال، جیبیت و وندار از جمله‌ی درگاه‌ها هستند و اسنپ‌پی، دیجی‌پی، ترب‌پی، ازکی‌وام و تارا از جمله‌ی سرویس‌های اعتباری. فهرست کامل در بخش [درگاه‌ها](#gateways-fa) آمده است.

- **خطاهای یکدست:** حدود ۶۵۰ کد خطای درگاه‌ها به ۳۳ کد و ۹ وضعیت تبدیل می‌شوند. کد و پیام خود درگاه هم در دسترس شماست.
- **چند درگاه هم‌زمان:** چند درگاه یا چند حساب از یک درگاه، از `.env` یا از دیتابیس خودتان، هر کدام با اولویت و سقف مبلغ.
- **بررسی پرداخت‌کننده:** مشخصات پرداخت‌کننده را به سفارش بدهید تا در درگاه‌هایی که این امکان را دارند، بدانید پول از کارت خود او آمده است یا نه.
- **callback امن:** پکیج callback تکراری، callback یک پرداخت دیگر، مبلغ متفاوت و پاسخ نرسیده را مدیریت می‌کند.
- **مبلغ بدون ابهام:** مبلغ همیشه با `rial(...)` یا `toman(...)` نوشته می‌شود تا ریال و تومان با هم اشتباه نشوند.
- **استرداد، استعلام و واریز:** پول را برگردانید، صاحب کارت یا شبا را استعلام کنید و به شبا پول واریز کنید، هر جا که درگاه از آن پشتیبانی کند.
- **لاگ:** همه‌ی درخواست‌ها در لاگ ثبت می‌شوند، بدون کلید، توکن یا شماره‌ی کامل کارت.

این پکیج هیچ مایگریشن، مسیر یا صفحه‌ای را خودش بارگذاری نمی‌کند. می‌توانید پرداخت را کنار سفارش نگه دارید یا دو جدول پکیج را منتشر کنید.

## فهرست

[نصب](#install-fa) · [دریافت پرداخت](#pay-fa) · [درگاه‌ها](#gateways-fa) · [چند درگاه هم‌زمان](#several-fa) · [صفحه‌ی انتخاب درگاه](#checkout-fa) · [بررسی پرداخت‌کننده](#payer-fa) · [خرید اقساطی](#bnpl-fa) · [استرداد و عملیات دیگر](#refund-fa) · [استعلام](#inquiries-fa) · [واریز به شبا](#payouts-fa) · [وضعیت‌های پرداخت](#statuses-fa) · [مدیریت خطاها](#errors-fa) · [پاسخ نرسیده](#lost-fa) · [لاگ](#logs-fa) · [ایونت‌ها](#events-fa) · [ذخیره‌ی پرداخت‌ها](#store-fa) · [تست](#fake-fa) · [درگاه دلخواه](#own-fa) · [تنظیمات](#settings-fa) · [آماده‌سازی برای محیط واقعی](#live-fa) · [مهاجرت از shetabit/payment](#migrate-fa) · [به‌روزرسانی](#upgrade-fa)

<a name="install-fa"></a>

## نصب

پکیج را در برنامه‌ی خود نصب کنید:

</div>

```sh go
go get github.com/spirket/laravel-pardakht
```

```sh rust
cargo add laravel-pardakht
```

```sh php
composer require spirket/laravel-pardakht
```

<div dir="rtl">

در Go و Rust، پکیج را همراه درگاه‌هایی که برنامه‌ی شما استفاده می‌کند ثبت کنید. در PHP، لاراول پکیج را خودش پیدا می‌کند و هر درگاهی که تنظیماتش در `.env` باشد فعال است:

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

سپس تنظیمات هر درگاه را به `.env` اضافه کنید. متغیرهای همه‌ی درگاه‌ها در بخش [درگاه‌ها](#gateways-fa) آمده است:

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

در Go و Rust، اگر تنظیمات درگاهی که ثبت کرده‌اید کامل نباشد، برنامه اجرا نمی‌شود. در PHP، درگاه بدون تنظیمات خاموش است و درگاهی که فقط بخشی از تنظیماتش نوشته شده باشد خطا می‌دهد.

<a name="pay-fa"></a>

## دریافت پرداخت

هر پرداخت از دو درخواست تشکیل می‌شود. درخواست اول پرداخت را شروع می‌کند و مشتری را به درگاه می‌فرستد. درخواست دوم callback است: مشتری از درگاه برمی‌گردد و شما پرداخت را تایید می‌کنید.

### آماده کردن سفارش

یک ستون JSON که می‌تواند `null` باشد به جدول سفارش‌ها اضافه کنید و آن را به نوع پرداخت cast کنید. نام این ستون در این راهنما `payment` است:

</div>

```go
Payment *db.JSON[pardakht.Payment] `json:"payment"` // در models.Order
```

```rust
pub payment: Option<Json<Payment>>, // در models::Order؛ نوع Json همان laravel::db::Json است
```

```php
use Negahi\Pardakht\Payment;

protected $casts = ['payment' => Payment::class]; // در App\Models\Order
```

<div dir="rtl">

### شروع پرداخت

پرداخت را شروع کنید، آن را در سفارش ذخیره کنید و مشتری را به درگاه بفرستید:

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
		ID:          rand.Text(), // برای هر تلاش یک شناسه‌ی جدید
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
        id: Uuid::now_v7().to_string(), // برای هر تلاش یک شناسه‌ی جدید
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
        id: (string) Str::ulid(), // برای هر تلاش یک شناسه‌ی جدید
        amount: Money::toman(250_000),
        callbackUrl: route('payments.callback', $order),
    ));
    $order->update(['payment' => $payment]);

    return Pardakht::redirect($payment);
}
```

<div dir="rtl">

> [!NOTE]
> برای هر تلاش یک `id` جدید بسازید. بیشتر درگاه‌ها شناسه‌ی تکراری را رد می‌کنند.

### تایید پرداخت

وقتی مشتری برمی‌گردد، همان پرداختی را که ذخیره کرده‌اید تایید کنید. تا زمانی که پرداخت را تایید نکنید، پول به شما نمی‌رسد. پس از تایید، پرداخت را تسویه کنید. بعضی درگاه‌ها بدون این مرحله پرداخت را تمام نمی‌کنند و در بقیه اثری ندارد، بنابراین همیشه آن را فراخوانی کنید:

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
use Illuminate\Http\Request;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Status;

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

> [!WARNING]
> هیچ‌وقت مبلغ یا شناسه را از callback نخوانید. پکیج callback را با پرداختی که ذخیره کرده‌اید مقایسه می‌کند و callback یک پرداخت دیگر را رد می‌کند.

مشتری می‌تواند callback را دو بار باز کند. در این حالت پرداخت `already_verified` دارد، اما فقط برنامه‌ی شما می‌داند که سفارش تحویل شده است یا نه. برای اینکه سفارش فقط یک بار تحویل شود، آن را با یک کوئری که شرط `where paid_at is null` دارد پرداخت‌شده کنید و فقط در صورتی تحویل دهید که این کوئری یک ردیف را تغییر داده باشد.

### ثبت مسیرها

بعضی درگاه‌ها مشتری را با درخواست `POST` از سایت خودشان برمی‌گردانند. مسیر callback باید هر دو متد `GET` و `POST` را بپذیرد و از بررسی CSRF معاف باشد:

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

// فایل bootstrap/app.php. در لاراول 10، متغیر $except در app/Http/Middleware/VerifyCsrfToken.php است.
$middleware->validateCsrfTokens(except: ['payments/*/callback']);
```

<div dir="rtl">

> [!WARNING]
> مسیر callback را پشت لاگین قرار ندهید. مرورگر در درخواست `POST` از یک سایت دیگر، کوکی session را ارسال نمی‌کند.

<a name="spa-fa"></a>

### انتقال به درگاه از SPA

در Vue، React یا اپلیکیشن موبایل، `redirect_url` و `redirect_fields` را به کلاینت برگردانید. هر دو بخشی از API پایدار پکیج هستند:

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

اگر پرداخت فیلد داشته باشد، مرورگر باید آن‌ها را با یک فرم POST کند. در غیر این صورت فقط آدرس را باز می‌کند:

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

- فرم را از خود صفحه ارسال کنید، نه با `fetch`، چون مشتری باید به صفحه‌ی درگاه برود.
- همه‌ی مقدارهای `redirect_fields` رشته هستند. نام آن‌ها را تغییر ندهید.
- فقط همین دو مقدار را به مرورگر برگردانید، نه کل پرداخت را.
- callback همچنان یک مسیر روی سرور شماست. پس از تایید پرداخت، مشتری را از آنجا به یک صفحه‌ی SPA بفرستید.

### فیلدهای پرداخت

پرداخت به صورت JSON این فیلدها را دارد:

| فیلد | توضیح |
| --- | --- |
| `id`، `gateway`، `amount` | شناسه‌ی شما، نام درگاه و مبلغ به ریال |
| `status` | یکی از [وضعیت‌ها](#statuses-fa) |
| `token` | شناسه‌ی پرداخت نزد درگاه |
| `tracking_code` | کد پیگیری برای نمایش به مشتری |
| `reference` | شماره‌ی مرجع بانک، اگر درگاه آن را برگرداند |
| `card` | شماره‌ی کارت، بدون رقم‌های میانی |
| `card_hash` | مقدار SHA-256 شماره‌ی کارت، اگر درگاه آن را برگرداند |
| `payer_matched` | `yes`، `no` یا `unknown`، اگر سفارش [پرداخت‌کننده](#payer-fa) داشته باشد |
| `payer` | بررسی‌های درگاه و هش‌هایی که هنگام تایید مقایسه می‌شوند |
| `already_verified` | اگر پرداخت قبلاً یک بار تایید شده باشد، true است |
| `redirect_url`، `redirect_fields` | جایی که مشتری پرداخت می‌کند |
| `meta` | داده‌هایی که درگاه بعداً لازم دارد |

Go و Rust همین فیلدها را با سبک نام‌گذاری خودشان دارند. در PHP این فیلدها property هستند، مانند `$payment->trackingCode`.

### ذخیره‌ی پرداخت و نتیجه‌های دیگر

خروجی پکیج همیشه یک شیء با نوع مشخص است: پرداخت، استرداد، واریز و پاسخ هر استعلام. هر کدام را می‌توانید در یک ستون JSON ذخیره کنید و دوباره به شکل همان شیء بخوانید:

</div>

```go
Payment *db.JSON[pardakht.Payment] `json:"payment"` // یک ستون JSON که می‌تواند null باشد
Refund  *db.JSON[pardakht.Refund]  `json:"refund"`
Account *db.JSON[pardakht.Account] `json:"account"` // پاسخ یک استعلام
```

```rust
pub payment: Option<Json<Payment>>, // یک ستون JSON که می‌تواند null باشد
pub refund: Option<Json<Refund>>,
pub account: Option<Json<Account>>, // پاسخ یک استعلام
```

```php
protected $casts = [
    'payment' => Payment::class, // یک ستون JSON که می‌تواند null باشد
    'refund' => Refund::class,
    'account' => Account::class, // پاسخ یک استعلام
];

$order->update(['payment' => $payment]);
$order->payment->trackingCode; // دوباره یک Payment است

// بدون مدل، یا برای یک API:
$array = $payment->toArray();
$payment = Payment::fromArray($array);
```

<div dir="rtl">

کل پرداخت را ذخیره کنید، چون عملیات بعدی مانند استرداد به همه‌ی آن نیاز دارند. برای جست‌وجو بر اساس یک فیلد، مانند کد پیگیری، آن را در یک ستون جداگانه هم نگه دارید یا ذخیره‌ی پرداخت‌ها را [به خود پکیج بسپارید](#store-fa).

<a name="gateways-fa"></a>

## درگاه‌ها

### امکانات درگاه‌ها

همه‌ی درگاه‌ها می‌توانند پرداخت را شروع و تایید کنند. این جدول نشان می‌دهد با هر درگاه چه عملیات دیگری می‌توانید انجام دهید:

| درگاه | لغو | استرداد | وضعیت | عملیات دیگر |
| --- | --- | --- | --- | --- |
| **بانک‌ها** | | | | |
| `saman` | ✓ تا ۵۰ دقیقه | — | — | — |
| `mellat` | ✓ پیش از تسویه، تا ۳ ساعت | ✓ کامل یا جزئی، پس از تسویه | ✓ | ✓ تسویه |
| `parsian` | ✓ | در پکیج نیست | ? | ? |
| `sadad` | ? | در پکیج نیست | ? | ? |
| `pasargad` | ✓ پیش از تایید | در پکیج نیست | ✓ | — |
| `irankish` | ✓ فقط همان روز | — | ✓ | — |
| `asanpardakht` | ✓ پیش از تسویه | — | — | ✓ تسویه |
| `sepehr` | ✓ | ? | ? | ? |
| **پرداخت‌یارها** | | | | |
| `zarinpal` | ✓ تا ۳۰ دقیقه | ✓ کامل یا جزئی | ✓ | — |
| `zibal` | — | ✓ کامل یا جزئی | ✓ | — |
| `jibit` | ✓ فقط بعضی حساب‌ها | ✓ کامل یا جزئی | ✓ | ✓ استعلام، واریز به شبا |
| `vandar` | — | ✓ کامل یا جزئی | ✓ | ✓ استعلام، واریز به شبا |
| `payping` | ✓ تا ۳۰ دقیقه | — | ✓ | — |
| `nextpay` | ✓ تا ۲۰ دقیقه | — | — | ✓ استعلام، واریز به شبا |
| `aqayepardakht` | — | — | ✓ | ✓ واریز به شبا |
| `novinopay` | — | — | — | — |
| `sepal` | — | — | ✓ | — |
| `paystar` | — | — | ✓ | — |
| `bitpay` | ? | ? | ? | ? |
| `shepa` | — | ✓ کامل یا جزئی | — | — |
| `parspal` | — | — | ✓ | — |
| `irandargah` | — | در پکیج نیست | ✓ | — |
| `payfa` | ? | ? | ? | ? |
| `sepordeh` | — | — | ✓ تا ۲۴ ساعت | — |
| **خرید اقساطی (BNPL)** | | | | |
| `digipay` | — | ✓ کامل یا جزئی | — | ✓ اعلام تحویل |
| `torobpay` | — | ✓ فقط کامل | ✓ | ✓ تسویه، کاهش مبلغ، امکان خرید اقساطی |
| `snapppay` | ✓ پیش از تسویه | ✓ فقط کامل | ✓ | ✓ تسویه، کاهش مبلغ، امکان خرید اقساطی |
| `azki` | ✓ | ? | ✓ | ? |
| `tara` | ? | ? | ? | ? |
| `bajet` | ? | ? | ✓ | ? |
| `vibe` | ? | ? | ? | ? |
| `etebarino` | ? | ? | ? | ? |

- **✓** یعنی پکیج از آن پشتیبانی می‌کند. متن کنار آن، محدودیت خود درگاه است.
- **در پکیج نیست** یعنی درگاه این امکان را دارد، اما باید از پنل یا API خود درگاه استفاده کنید.
- **—** یعنی این امکان در مستندات درگاه نیست.
- **?** یعنی مستندات کامل درگاه عمومی نیست و باید از خود درگاه بپرسید.

ستون‌های جدول این عملیات هستند:

- **لغو (reverse)** کل پرداخت را کمی پس از انجام آن باطل می‌کند. مثلاً زمانی که کالا تمام شده است.
- **استرداد (refund)** کل پول یا بخشی از آن را بعداً به مشتری برمی‌گرداند. مثلاً زمانی که مشتری کالایی را مرجوع می‌کند.
- **وضعیت (status)** مشخص می‌کند پرداخت انجام شده است یا نه و چیزی را تغییر نمی‌دهد.
- **تسویه (settle)** پرداخت را پس از تایید تمام می‌کند. بدون آن ممکن است پول به مشتری برگردد.
- **اعلام تحویل (deliver)** به سرویس اعتباری خبر می‌دهد که کالا به دست مشتری رسیده است.
- **کاهش مبلغ (update)** مبلغ یک خرید اعتباری را پس از مرجوع شدن کالا کم می‌کند.
- **امکان خرید اقساطی (eligibility)** مشخص می‌کند مشتری می‌تواند این مبلغ را قسطی بخرد یا نه.
- **[استعلام](#inquiries-fa)** صاحب کارت، شبا یا شماره‌ی موبایل را مشخص می‌کند و **[واریز به شبا](#payouts-fa)** به یک شبا پول می‌فرستد.

عملیاتی که در جدول ✓ ندارد خطای `unsupported` می‌دهد و درخواستی ارسال نمی‌شود.

### شرایط هر درگاه

- **پاسارگاد** پرداخت را فقط پیش از تایید لغو می‌کند. پس از آن، برای استرداد شماره‌ی کامل کارت مشتری را می‌خواهد که در هیچ پرداختی نیست.
- **ملت** فقط پرداخت تسویه‌شده را مسترد می‌کند و پول را از اعتبار فروشگاه شما نزد خودش برمی‌دارد. اگر اعتبار کافی نباشد، خطای `insufficient_balance` می‌گیرید. از به‌پرداخت بخواهید استرداد را برای ترمینال شما فعال کند. هر پرداخت می‌تواند تا سقف مبلغ خود چند استرداد داشته باشد. شناسه‌ی استرداد باید با شناسه‌ی همه‌ی سفارش‌ها متفاوت باشد.
- **سداد و پارسیان** استرداد را به شکل یک سرویس جداگانه دارند که مستندات آن عمومی نیست، بنابراین پکیج از آن استفاده نمی‌کند.
- **ایران‌کیش** پرداختی را هم که مشتری آن برنگشته است پیدا می‌کند. اگر وضعیت `pending` باشد، مشتری پول را پرداخت کرده و شما باید آن را تایید کنید: تایید را با پرداختی که از وضعیت گرفته‌اید و بدون callback فراخوانی کنید. پرداختی که انجام نشده است خطا می‌دهد، مانند `in_progress`.
- **ایران‌کیش و سپهر** فقط در صورتی پرداخت را لغو می‌کنند که بانک این اجازه را به ترمینال شما داده باشد. ایران‌کیش این کار را تا ساعت ۲۳:۴۵ همان روز انجام می‌دهد.
- **آسان‌پرداخت** پرداخت را تا پیش از تسویه لغو می‌کند و ۳ ساعت پس از پرداخت، خودش آن را تسویه می‌کند.
- **زرین‌پال** برای استرداد به `ZARINPAL_ACCESS_TOKEN` و `ZARINPAL_TERMINAL_ID` نیاز دارد و در محیط آزمایشی استرداد ندارد. وضعیت استرداد را اعلام نمی‌کند، بنابراین `RefundStatus` خطای `unsupported` می‌دهد.
- **زیبال** پول را از حساب بانکی شرکت شما که به آن متصل است برمی‌گرداند و به `ZIBAL_ACCESS_TOKEN` و `ZIBAL_ACCOUNT_ID` نیاز دارد. اگر بانک هنوز اجازه بدهد، استرداد کل پرداخت همان لحظه انجام می‌شود.
- **شپا** پول را از موجودی سرویس استرداد خود برمی‌گرداند که باید فعال شدن آن را از شپا بخواهید. وضعیت استرداد را اعلام نمی‌کند، بنابراین `RefundStatus` خطای `unsupported` می‌دهد.
- **ایران‌درگاه** استرداد دارد، اما فیلدهای درخواست آن را مستند نکرده است.
- **پی‌پینگ** فقط وضعیت پرداخت موفق را مستند کرده است. وضعیت‌های دیگر با شماره‌ی خود درگاه و کد `unknown_error` برمی‌گردند. فقط پرداختی را لغو می‌کند که با `isReversible` در `extra` سفارش شروع شده باشد.
- **وندار** پول را از کیف پول شما نزد خودش برمی‌گرداند و فقط برای پرداخت‌هایی که از سامان یا به‌پرداخت گذشته‌اند.
- **آقای پرداخت** برای وضعیت به `AQAYEPARDAKHT_ACCOUNT` و `AQAYEPARDAKHT_CODE` نیاز دارد. فقط اعلام می‌کند که مشتری پرداخت کرده است، نه اینکه شما آن را تایید کرده‌اید، بنابراین پرداخت تا زمان تایید `pending` می‌ماند. پرداخت انجام‌نشده خطای `in_progress` می‌دهد.

> [!WARNING]
> ملت، زرین‌پال و وندار نمی‌توانند استردادی را که پاسخ آن نرسیده است پیدا کنند و استرداد `unknown` می‌ماند. پیش از ارسال دوباره، پنل درگاه را بررسی کنید، وگرنه ممکن است پول دو بار به مشتری برگردد.

<a name="banks-fa"></a>

### بانک‌ها

| درگاه | مبلغ (تومان) | مهلت تایید |
| --- | --- | --- |
| `saman` | | ۳۰ دقیقه |
| `mellat` | | |
| `parsian` | | |
| `sadad` | | |
| `pasargad` | | ۱۰ دقیقه |
| `irankish` | | |
| `asanpardakht` | | ۳۰ دقیقه |
| `sepehr` | | |

خانه‌ی خالی یعنی درگاه محدودیتی را مستند نکرده است. مبلغ خارج از محدوده، پیش از ارسال هر درخواستی خطای `amount_out_of_range` می‌دهد.

خط‌های درگاه خود را در `.env` کپی کنید:

**`saman`**

</div>

```ini
SAMAN_TERMINAL_ID=
```

<div dir="rtl">

**`mellat`**

</div>

```ini
MELLAT_TERMINAL_ID=
MELLAT_USERNAME=
MELLAT_PASSWORD=
```

<div dir="rtl">

**`parsian`**

</div>

```ini
PARSIAN_PIN=
```

<div dir="rtl">

**`sadad`**

</div>

```ini
SADAD_MERCHANT_ID=
SADAD_TERMINAL_ID=
SADAD_KEY=
```

<div dir="rtl">

**`pasargad`**

</div>

```ini
PASARGAD_USERNAME=
PASARGAD_PASSWORD=
PASARGAD_TERMINAL_NUMBER=

# اختیاری: آدرس دیگر
# PASARGAD_URL=https://pep.shaparak.ir/dorsa1

# برای بررسی پرداخت‌کننده، فقط پس از فعال شدن آن از سوی درگاه
# PASARGAD_PAYER_CHECKS=national_code,mobile
```

<div dir="rtl">

**`irankish`**

</div>

```ini
IRANKISH_TERMINAL_ID=
IRANKISH_ACCEPTOR_ID=
IRANKISH_PASSWORD=
IRANKISH_PUBLIC_KEY="-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----"

# برای بررسی پرداخت‌کننده، فقط پس از فعال شدن آن از سوی درگاه
# IRANKISH_PAYER_CHECKS=national_code
```

<div dir="rtl">

**`asanpardakht`**

</div>

```ini
ASANPARDAKHT_USERNAME=
ASANPARDAKHT_PASSWORD=
ASANPARDAKHT_MERCHANT_CONFIG_ID=
```

<div dir="rtl">

**`sepehr`**

</div>

```ini
SEPEHR_TERMINAL_ID=
```

<div dir="rtl">

**سامان** این شرایط را دارد:

- آی‌پی سرور خود را در سامان ثبت کنید. در غیر این صورت هیچ پرداختی شروع نمی‌شود.
- مرورگر باید یک فرم را به سامان POST کند، بنابراین از redirect پکیج استفاده کنید یا [فرم را خودتان ارسال کنید](#spa-fa). سامان بررسی می‌کند که مشتری از کدام سایت آمده است، پس هدر `Referrer-Policy: no-referrer` را ارسال نکنید.
- سامان پرداخت را با رسیدی که در callback می‌آید شناسایی می‌کند. اگر مشتری برنگردد، تایید خطای `in_progress` می‌دهد و سامان پول را پس از ۳۰ دقیقه برمی‌گرداند.
- پکیج هر رسید را یک روز در کش نگه می‌دارد تا رسیدی را که برای پرداخت دیگری استفاده شده است نپذیرد. از کشی استفاده کنید که بین همه‌ی سرورهای شما مشترک باشد.
- ترمینالی که بلوپی دارد به تنظیم دیگری نیاز ندارد.

بیشتر بانک‌های دیگر هم آی‌پی سرور شما را لازم دارند. علاوه بر آن:

- **ملت و آسان‌پرداخت** پس از تایید، وضعیت `verified` می‌دهند و اگر تسویه نکنید پول را به مشتری برمی‌گردانند. تسویه را مانند مثال بالا همیشه فراخوانی کنید.
- **ملت، پارسیان، سداد، پاسارگاد، ایران‌کیش، آسان‌پرداخت، سپهر، بیت‌پی و اعتبارینو** فقط عدد را به عنوان شناسه‌ی سفارش می‌پذیرند. اگر شناسه‌ی شما عددی با حداکثر ۱۵ رقم باشد، پکیج همان را ارسال می‌کند. در غیر این صورت یک عدد ۱۵ رقمی از روی آن می‌سازد که همیشه یکسان است. در Go، تابع `pardakht.Number(id)` این عدد را برمی‌گرداند.
- **ایران‌کیش** یک کلید عمومی به شما می‌دهد. متن PEM را در `.env` در یک خط و داخل گیومه بنویسید و به جای پایان هر خط `\n` بگذارید.
- **سپهر** از پورت 8081 استفاده می‌کند، بنابراین فایروال شما باید اتصال خروجی به این پورت را باز بگذارد.

<a name="facilitators-fa"></a>

### پرداخت‌یارها

| درگاه | مبلغ (تومان) | مهلت تایید |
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

خط‌های درگاه خود را در `.env` کپی کنید:

**`zarinpal`**

</div>

```ini
ZARINPAL_MERCHANT_ID=

# برای تست
# ZARINPAL_SANDBOX=true

# برای استرداد
# ZARINPAL_ACCESS_TOKEN=
# ZARINPAL_TERMINAL_ID=
```

<div dir="rtl">

**`zibal`**

</div>

```ini
ZIBAL_MERCHANT=

# برای تست
# ZIBAL_MERCHANT=zibal

# برای استرداد
# ZIBAL_ACCESS_TOKEN=
# ZIBAL_ACCOUNT_ID=
```

<div dir="rtl">

**`jibit`**

</div>

```ini
JIBIT_API_KEY=
JIBIT_SECRET_KEY=

# برای استعلام
# JIBIT_INQUIRY_API_KEY=
# JIBIT_INQUIRY_SECRET_KEY=

# برای واریز
# JIBIT_PAYOUT_API_KEY=
# JIBIT_PAYOUT_SECRET_KEY=
# JIBIT_PAYOUT_IBAN=

# برای بررسی پرداخت‌کننده، فقط پس از فعال شدن آن از سوی درگاه
# JIBIT_PAYER_CHECKS=national_code,cards
```

<div dir="rtl">

**`vandar`**

</div>

```ini
VANDAR_API_KEY=

# برای استرداد، استعلام و واریز
# VANDAR_BUSINESS=
# VANDAR_REFRESH_TOKEN=
```

<div dir="rtl">

**`payping`**

</div>

```ini
PAYPING_TOKEN=
```

<div dir="rtl">

**`nextpay`**

</div>

```ini
NEXTPAY_API_KEY=

# برای استعلام
# NEXTPAY_INQUIRY_API=

# برای واریز
# NEXTPAY_WID=
# NEXTPAY_AUTH=
```

<div dir="rtl">

**`aqayepardakht`**

</div>

```ini
AQAYEPARDAKHT_PIN=

# برای تست
# AQAYEPARDAKHT_PIN=sandbox

# برای وضعیت و واریز
# AQAYEPARDAKHT_ACCOUNT=
# AQAYEPARDAKHT_CODE=
```

<div dir="rtl">

**`novinopay`**

</div>

```ini
NOVINOPAY_MERCHANT_ID=

# برای تست
# NOVINOPAY_MERCHANT_ID=test
```

<div dir="rtl">

**`sepal`**

</div>

```ini
SEPAL_API_KEY=

# برای تست
# SEPAL_SANDBOX=true
```

<div dir="rtl">

**`paystar`**

</div>

```ini
PAYSTAR_GATEWAY_ID=
PAYSTAR_SIGN_KEY=
```

<div dir="rtl">

**`bitpay`**

</div>

```ini
BITPAY_API_KEY=
```

<div dir="rtl">

**`shepa`**

</div>

```ini
SHEPA_API_KEY=

# برای تست
# SHEPA_SANDBOX=true
```

<div dir="rtl">

**`parspal`**

</div>

```ini
PARSPAL_API_KEY=

# برای تست
# PARSPAL_SANDBOX=true
```

<div dir="rtl">

**`irandargah`**

</div>

```ini
IRANDARGAH_TOKEN=

# برای تست
# IRANDARGAH_SANDBOX=true
```

<div dir="rtl">

**`payfa`**

</div>

```ini
PAYFA_API_KEY=
```

<div dir="rtl">

**`sepordeh`**

</div>

```ini
SEPORDEH_MERCHANT_ID=

# برای تست
# SEPORDEH_SANDBOX=true
```

<div dir="rtl">

**refresh token وندار** برای استرداد، استعلام و واریز لازم است:

- اولین توکن را از پنل وندار در `.env` کپی کنید. وندار توکن را با هر بار استفاده تغییر می‌دهد و پکیج جدیدترین توکن را در کش نگه می‌دارد. از کشی ماندگار و مشترک بین همه‌ی سرورها استفاده کنید، مانند Redis.
- توکن پس از ۱۰ روز استفاده نشدن منقضی می‌شود. برای حفظ آن، روزی یک بار از scheduler [موجودی](#payout-status-fa) را بگیرید.
- اگر داده‌های کش پاک شد، یک توکن جدید از پنل در `.env` بنویسید.

<a name="credit-fa"></a>

### سرویس‌های اعتباری

| سرویس | مبلغ (تومان) | مهلت تایید |
| --- | --- | --- |
| `digipay` | | ۳ دقیقه |
| `torobpay` | ۲۰٬۰۰۰ تا ۱۰۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `snapppay` | | |
| `azki` | | |
| `tara` | | |
| `bajet` | | |
| `vibe` | | |
| `etebarino` | | |

خط‌های سرویس خود را در `.env` کپی کنید:

**`digipay`**

</div>

```ini
DIGIPAY_CLIENT_ID=
DIGIPAY_CLIENT_SECRET=
DIGIPAY_USERNAME=
DIGIPAY_PASSWORD=

# اختیاری: آدرس دیگر
# DIGIPAY_URL=https://api.mydigipay.com/digipay/api
```

<div dir="rtl">

**`torobpay`**

</div>

```ini
TOROBPAY_CLIENT_ID=
TOROBPAY_CLIENT_SECRET=
TOROBPAY_USERNAME=
TOROBPAY_PASSWORD=

# اختیاری: آدرس دیگر
# TOROBPAY_URL=https://cpg.torobpay.com
```

<div dir="rtl">

**`snapppay`**

</div>

```ini
SNAPPPAY_CLIENT_ID=
SNAPPPAY_CLIENT_SECRET=
SNAPPPAY_USERNAME=
SNAPPPAY_PASSWORD=

# اختیاری: آدرس دیگر
# SNAPPPAY_URL=https://api.snapppay.ir
```

<div dir="rtl">

**`azki`**

</div>

```ini
AZKI_MERCHANT_ID=
AZKI_KEY=

# اختیاری: آدرس دیگر
# AZKI_URL=https://api.azkivam.com
```

<div dir="rtl">

**`tara`**

</div>

```ini
TARA_USERNAME=
TARA_PASSWORD=

# اختیاری
# TARA_SERVICE_ID=101
# TARA_URL=https://pay.tara360.ir
```

<div dir="rtl">

**`bajet`**

</div>

```ini
BAJET_USERNAME=
BAJET_PASSWORD=
BAJET_TERMINAL_ID=

# اختیاری: آدرس دیگر
# BAJET_URL=https://jetpay.mybajet.ir
```

<div dir="rtl">

**`vibe`**

</div>

```ini
VIBE_API_KEY=
```

<div dir="rtl">

**`etebarino`**

</div>

```ini
ETEBARINO_MERCHANT_CODE=
ETEBARINO_TERMINAL_CODE=
ETEBARINO_USERNAME=
ETEBARINO_PASSWORD=
```

<div dir="rtl">

این سرویس‌ها به اطلاعات بیشتری از سفارش نیاز دارند. بخش [خرید اقساطی](#bnpl-fa) را ببینید.

<a name="sources-fa"></a>

### منابع

هر درگاه این پکیج بر اساس یکی از این منابع نوشته شده است:

| منبع | درگاه‌ها |
| --- | --- |
| مستندات خود درگاه | سامان، زرین‌پال، زیبال، جیبیت، وندار، پی‌پینگ، نکست‌پی، آقای پرداخت، نوینوپی، سپال، پی‌استار، شپا، پارس‌پال، ایران‌درگاه، سپرده، پاسارگاد، ایران‌کیش، آسان‌پرداخت، دیجی‌پی، ترب‌پی و ملت |
| کد پکیج‌های متن‌باز دیگری که با این درگاه کار می‌کنند | پارسیان، سداد، سپهر، بیت‌پی، پی‌فا، اسنپ‌پی، ازکی‌وام، تارا، باجت، وایب و اعتبارینو |

ملت بر اساس نسخه‌ی ۱٫۲۹ راهنمای خود به‌پرداخت از سال ۱۴۰۲ نوشته شده است و `RefundStatus` آن بر اساس راهنمایی قدیمی‌تر از سال ۲۰۱۰. وضعیت پرداخت ایران‌کیش و استرداد زرین‌پال از روی پکیج‌ها و SDKهای متن‌باز نوشته شده‌اند، چون در مستندات عمومی نیستند.

درگاه‌های ردیف دوم مستندات کامل خود را فقط به پذیرنده‌ها می‌دهند. اگر یکی از آن‌ها کدی برگرداند که پکیج نمی‌شناسد، `unknown_error` می‌گیرید. اگر مستندات را دارید یا تفاوتی دیدید، لطفاً [یک issue باز کنید](https://github.com/spirket/laravel-pardakht/issues).

آیدی‌پی و Pay.ir پشتیبانی نمی‌شوند.

<a name="several-fa"></a>

## چند درگاه هم‌زمان

همه‌ی درگاه‌هایی که تنظیم کرده‌اید هم‌زمان فعال‌اند و هر سفارش می‌تواند یکی را انتخاب کند. برای حساب دوم در یک درگاه، نامی جداگانه به آن بدهید. متغیرهای آن با همین نام شروع می‌شوند:

</div>

```go
pardakht.New(
	zarinpal.New(),                   // ZARINPAL_MERCHANT_ID
	&zarinpal.Gateway{Name: "shop2"}, // SHOP2_MERCHANT_ID
	torobpay.New(),                   // متغیر TOROBPAY_CLIENT_ID و بقیه
)
```

```rust
PardakhtServiceProvider::new()
    .gateway(Zarinpal::default()) // ZARINPAL_MERCHANT_ID
    .gateway(Zarinpal { name: "shop2".into(), ..Default::default() }) // SHOP2_MERCHANT_ID
    .gateway(TorobPay::default()) // متغیر TOROBPAY_CLIENT_ID و بقیه
```

```php
// فایل config/pardakht.php، در gateways
'shop2' => [
    'driver' => Gateways\Zarinpal::class,
    'merchant_id' => env('SHOP2_MERCHANT_ID'),
],
```

<div dir="rtl">

سفارشی که درگاه آن مشخص نشده است به `PARDAKHT_GATEWAY` می‌رود یا به اولین درگاهی که مبلغ را می‌پذیرد. برای اینکه در صورت شروع نشدن پرداخت، درگاه دیگری امتحان شود، آن را در `fallback` بنویسید:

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

پکیج از `fallback` فقط هنگام شروع پرداخت استفاده می‌کند که هنوز پولی جابه‌جا نشده است. فیلد `gateway` در پرداخت مشخص می‌کند کدام درگاه آن را پذیرفته است. پرداختی که شروع شده هیچ‌وقت به درگاه دیگری منتقل نمی‌شود.

<a name="accounts-fa"></a>

### حساب‌ها در دیتابیس

می‌توانید حساب‌ها را در دیتابیس نگه دارید تا مدیر سایت بدون انتشار نسخه‌ی جدید یا راه‌اندازی دوباره آن‌ها را تغییر دهد. تابعی به پکیج بدهید که حساب‌ها را برگرداند:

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
			Priority: row.Priority,             // کمترین عدد اول است
			Limit:    pardakht.Rial(row.Limit), // برای هر پرداخت؛ صفر یعنی بدون سقف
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
            priority: row.priority,             // کمترین عدد اول است
            limit: row.limit.map(Money::rial), // برای هر پرداخت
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
        priority: $row->priority, // کمترین عدد اول است
        limit: $row->limit === null ? null : Money::rial($row->limit), // برای هر پرداخت
    )));
}
```

<div dir="rtl">

پکیج این تابع را در هر عملیات یک بار فراخوانی می‌کند و نتیجه را نگه نمی‌دارد. هر تغییری بلافاصله اعمال می‌شود، حتی در Octane و queue workerها. در Go، تابع `drivers.All()` از `github.com/spirket/laravel-pardakht/drivers` می‌آید و همه‌ی درگاه‌ها را دارد.

- **`settings`** متغیرهای درگاه را با حروف کوچک و بدون پیشوند دارد: `merchant_id` برای `ZARINPAL_MERCHANT_ID`. در PHP، نام‌ها همان نام‌های `config/pardakht.php` هستند. تنظیمی که نوشته نشده باشد از `.env` خوانده نمی‌شود.
- **انتخاب حساب:** سفارش می‌تواند نام یک حساب را داشته باشد. سفارشی که نام یک درایور مانند `zarinpal` را دارد یا درگاهی ندارد، به اولین حساب فعال به ترتیب `priority` می‌رود که مبلغ را بپذیرد. از `PARDAKHT_GATEWAY` استفاده نمی‌شود.
- **`limit`** بیشترین مبلغ یک پرداخت است. پرداخت بزرگ‌تر به حساب بعدی می‌رود.
- **`active`:** حساب غیرفعال پرداخت جدید نمی‌گیرد، اما پرداخت‌های قبلی آن را همچنان می‌توانید تایید یا مسترد کنید.
- **خطاها:** حسابی که تنظیمات اشتباه دارد کنار گذاشته می‌شود و خطای آن در لاگ می‌آید. اگر تابع خطا بدهد، چیزی ارسال نمی‌شود: شروع پرداخت ناموفق است و تایید `unknown` می‌شود تا job شما دوباره آن را امتحان کند.
- **بدون حساب:** اگر تابع حسابی برنگرداند، پکیج از درگاه‌های `.env` یا کد شما استفاده می‌کند.

> [!WARNING]
> ستون `settings` را رمزنگاری کنید، چون کلیدهای شما در آن است. برای کنار گذاشتن یک حساب، آن را غیرفعال کنید. حساب را حذف نکنید و نام آن را به حساب دیگری ندهید، چون پرداخت‌های قبلی به آن نیاز دارند.

اگر برنامه‌ی شما چند مشتری (tenant) جدا دارد و نام حساب‌های آن‌ها یکی است، برای هر کدام یک پیشوند کش جدا بگذارید. پکیج قفل‌ها، توکن‌های دسترسی و پرداخت‌های تاییدشده را با نام حساب در کش نگه می‌دارد.

<a name="checkout-fa"></a>

## صفحه‌ی انتخاب درگاه

برای اینکه مشتری درگاه را انتخاب کند، `Available` را با مبلغ سفارش فراخوانی کنید. این متد درگاه‌هایی را برمی‌گرداند که این مبلغ را می‌پذیرند:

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

درگاه‌هایی که مبلغ در محدوده‌ی آن‌ها نیست کنار گذاشته می‌شوند و پذیرش مبلغ از ترب‌پی و اسنپ‌پی پرسیده می‌شود. پکیج حداکثر ۵ ثانیه برای پاسخ آن‌ها صبر می‌کند. اگر در یک درگاه چند [حساب](#accounts-fa) داشته باشید، فقط اولین حسابی که مبلغ را می‌پذیرد برمی‌گردد.

برای گرفتن فهرست همه‌ی درگاه‌ها بدون ارسال درخواست، از `Gateways`، `gateways` یا `Pardakht::gateways()` استفاده کنید.

<a name="payer-fa"></a>

## بررسی پرداخت‌کننده

کیف پول، صرافی یا شرکت وام‌دهنده باید بداند که پول از حساب خود مشتری آمده است. برای این بررسی، یک `payer` به سفارش بدهید و هر چه از مشتری می‌دانید در آن بنویسید: کد ملی، شماره‌ی موبایل یا کارت‌هایی که اجازه‌ی پرداخت دارند:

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

<div dir="rtl">

فیلد `customer` در سفارش چیز دیگری است و درگاه فقط برای پر کردن صفحه‌ی خود از آن استفاده می‌کند.

### بررسی‌های هر درگاه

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

</div>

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

<div dir="rtl">

### خواندن نتیجه

پس از تایید پرداخت، نتیجه در `payer_matched` است:

</div>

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

<div dir="rtl">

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

<a name="bnpl-fa"></a>

## خرید اقساطی

سرویس اعتباری مانند هر درگاه دیگری کار می‌کند، اما به اطلاعات بیشتری از سفارش نیاز دارد.

### ساختن سفارش

کالاها و مشخصات مشتری را به سفارش بدهید. جمع کالاها، مالیات و هزینه‌ی ارسال، منهای تخفیف، باید با مبلغ سفارش برابر باشد. پکیج این را پیش از ارسال هر درخواستی بررسی می‌کند:

</div>

```go
pardakht.Order{
	ID:          rand.Text(),
	Amount:      pardakht.Toman(275_000), // 2 × 120,000 + 50,000 هزینه‌ی ارسال - 15,000 تخفیف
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
    amount: Money::toman(275_000), // 2 × 120,000 + 50,000 هزینه‌ی ارسال - 15,000 تخفیف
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
    amount: Money::toman(275_000), // 2 × 120,000 + 50,000 هزینه‌ی ارسال - 15,000 تخفیف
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

### فیلدهای لازم

- **ترب‌پی** به کالاها و همه‌ی مشخصات مشتری به جز ایمیل نیاز دارد.
- **اسنپ‌پی** به کالاها و شماره‌ی موبایل نیاز دارد. شناسه‌ی سفارش باید ۵ تا ۱۰ رقم باشد یا دست‌کم یک حرف داشته باشد.
- **ازکی‌وام** به کالاها و شماره‌ی موبایل نیاز دارد.
- **تارا** به کالاها، شماره‌ی موبایل و آی‌پی مشتری نیاز دارد. آی‌پی را با نام `ip` در `extra` سفارش بنویسید.
- **وایب** و **اعتبارینو** به کالاها نیاز دارند. در اعتبارینو، `category` هر کالا گروه کالایی است که این سرویس به فروشگاه شما داده است.
- **باجت** مقدارهای `nationalId` مشتری و `basketItems` را در `extra` می‌پذیرد.
- **دیجی‌پی** به شماره‌ی موبایل و برای خرید اقساطی به کالاها هم نیاز دارد. هر کالا می‌تواند `kind` داشته باشد: بادوام، نیمه‌بادوام، مصرفی یا خدمات.

### تمام کردن خرید

- **ترب‌پی و اسنپ‌پی** پس از تایید، وضعیت `verified` می‌دهند و تسویه پرداخت را `paid` می‌کند. ترب‌پی پس از ۱۰ دقیقه خودش تسویه می‌کند.
- **اسنپ‌پی** پیش از تسویه لغو و پس از آن استرداد دارد. برای برگرداندن بخشی از پول، update را با کالاهای باقی‌مانده فراخوانی کنید.
- **دیجی‌پی** پس از رسیدن کالای خرید اعتباری به مشتری، به فراخوانی deliver نیاز دارد. اگر خرید را تا ۳ دقیقه تایید نکنید، پول به مشتری برمی‌گردد.

<a name="refund-fa"></a>

## استرداد و عملیات دیگر

### استرداد یک پرداخت

به هر استرداد یک شناسه از خودتان بدهید و پیش از ارسال، آن را مانند پرداخت ذخیره کنید:

</div>

```go
refund, err := pardakht.RefundPayment(ctx, payment, pardakht.Refund{ID: "r-1001", Amount: pardakht.Toman(50_000)})
// استرداد را ذخیره کنید. بعداً، اگر StatusRefundPending یا StatusUnknown بود:
refund, err = pardakht.RefundStatus(ctx, payment, refund)
```

```rust
let refund = laravel_pardakht::refund(
    &payment,
    Refund { id: "r-1001".into(), amount: Money::toman(50_000), ..Default::default() },
)
.await?;
// استرداد را ذخیره کنید. بعداً، اگر RefundPending یا Unknown بود:
let refund = laravel_pardakht::refund_status(&payment, refund).await?;
```

```php
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Refund;

$refund = Pardakht::refund($payment, new Refund('r-1001', Money::toman(50_000)));
// مقدار $refund->toArray() را ذخیره کنید. بعداً، اگر RefundPending یا Unknown بود:
$refund = Pardakht::refundStatus($payment, $refund);
```

<div dir="rtl">

استرداد معمولاً مدتی `refund_pending` می‌ماند.

> [!WARNING]
> اگر پاسخ استرداد نرسد، وضعیت آن `unknown` است. برای آن استرداد تازه‌ای با شناسه‌ی دیگر نسازید، چون ممکن است پول دو بار برگردد. وضعیت همان استرداد اول را بگیرید.

- **شناسه‌ی تکراری:** هر استرداد فقط یک بار ارسال می‌شود. اگر دو درخواست یک شناسه را بفرستند یا یک job دوباره اجرا شود، درخواست دوم همان پاسخ اول را می‌گیرد. اگر پاسخ اول نرسیده باشد، خطای `unknown_result` می‌گیرد و چیزی ارسال نمی‌شود.
- **ارسال دوباره:** همان شناسه را وقتی می‌توانید دوباره بفرستید که درگاه آن را حتماً رد کرده باشد، یا وضعیت آن `failed` یا `refund_not_found` باشد. همان شناسه با مبلغ دیگر خطای `duplicate_order` می‌دهد.
- **چند استرداد برای یک پرداخت:** پکیج مبلغ هر استرداد را با مبلغ پرداخت مقایسه می‌کند، نه جمع آن‌ها را. جمع را خودتان نگه دارید و آن را در یک تراکنش حساب کنید که سفارش را قفل کرده است.

پکیج هر استرداد را ۳۰ روز در کش به یاد دارد. اگر [ذخیره‌ی پرداخت‌ها](#store-fa) فعال باشد، ایونت‌های ذخیره‌شده را هم نگاه می‌کند.

### عملیات دیگر

[درگاه‌هایی که پشتیبانی می‌کنند](#gateways-fa) این عملیات را هم دارند:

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

| عملیات | کاربرد |
| --- | --- |
| لغو (reverse) | کل پرداخت را پیش از تسویه‌ی بانک باطل می‌کند |
| اعلام تحویل (deliver) | به سرویس اعتباری خبر می‌دهد که کالا به مشتری رسیده است |
| کاهش مبلغ (update) | پس از مرجوعی، پرداخت اعتباری را به کالاهای باقی‌مانده محدود می‌کند |
| وضعیت (status) | وضعیت پرداخت را می‌گیرد و چیزی را تغییر نمی‌دهد. پرداختی که تایید نکرده‌اید اینجا `pending` است، حتی اگر مشتری پرداخت کرده باشد |

<a name="inquiries-fa"></a>

## استعلام

وندار، جیبیت و نکست‌پی می‌توانند صاحب کارت یا شبا را مشخص کنند و بگویند دو مشخصه متعلق به یک نفر است یا نه. وندار و جیبیت استعلام اتباع خارجی و شرکت‌ها را هم دارند. هر استعلام کارمزد دارد، بنابراین پاسخ آن را ذخیره کنید.

### تنظیم استعلام

</div>

```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```

<div dir="rtl">

این تنظیمات از تنظیمات پرداخت جدا هستند و می‌توانید فقط یکی از آن‌ها را داشته باشید. شرکتی که فقط برای استعلام از آن استفاده می‌کنید در صفحه‌ی انتخاب درگاه نمی‌آید و هیچ‌وقت درگاه پیش‌فرض نمی‌شود. پیش از استفاده از وندار، بخش [refresh token](#facilitators-fa) آن را بخوانید.

### انجام استعلام

</div>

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

<div dir="rtl">

تاریخ‌ها شمسی هستند. کارت، شبا و تاریخ را می‌توانید با فاصله، خط تیره یا اسلش بنویسید.

- **عکس‌ها** به شکل data URL هستند و می‌توانید آن‌ها را در `<img>` بگذارید. عکسی که در ثبت احوال نباشد خالی است. اگر هیچ عکسی نباشد، `not_found` می‌گیرید.
- **صاحبان امضا** شامل متن ثبت شرکت‌ها درباره‌ی امضاهای تعهدآور و اعضای هیئت مدیره است. ممکن است دوره‌ی یک عضو تمام شده باشد، پس تاریخ پایان آن را بررسی کنید.
- **تاریخ‌های اتباع خارجی و شرکت‌ها** با قالب خود ارائه‌دهنده برمی‌گردند. در وندار، تاریخ‌های اتباع خارجی و اعضای هیئت مدیره میلادی هستند.

### استعلام‌های پشتیبانی‌شده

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

### بررسی نتیجه

- اگر ارائه‌دهنده شماره را نشناسد، خطای `not_found` می‌گیرید.
- اگر دو مقدار به هم تعلق نداشته باشند، خطایی رخ نمی‌دهد و `matched` برابر false است.
- اگر حساب شما نزد ارائه‌دهنده موجودی نداشته باشد، `insufficient_balance` می‌گیرید.

خطای استعلام وضعیت پرداخت ندارد. پرسش‌ها و پاسخ‌ها هویت افراد را مشخص می‌کنند، بنابراین هیچ‌وقت در لاگ نمی‌آیند و ایونتی هم ندارند.

<a name="payouts-fa"></a>

## واریز به شبا

با واریز، از حساب خود در وندار، جیبیت یا نکست‌پی به هر شبایی پول می‌فرستید، مثلاً برای یک فروشنده. آقای پرداخت فقط به شباهایی واریز می‌کند که در پنل آن ثبت کرده‌اید.

### تنظیم واریز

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

- **وندار:** ابتدا بخش [refresh token](#facilitators-fa) آن را بخوانید.
- **جیبیت** ممکن است برای مبلغ‌های بزرگ‌تر آی‌پی سرور شما را بخواهد. بدون `JIBIT_PAYOUT_IBAN`، موجودی `unsupported` است.
- **آقای پرداخت** به `AQAYEPARDAKHT_PIN` هم نیاز دارد.

### ارسال واریز

</div>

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

<div dir="rtl">

هر ارائه‌دهنده قوانین خود را دارد:

- **وندار** به `reason` نیاز دارد که یکی از کدهای بانک مرکزی است، مانند `GDDS`. مبلغ باید بر حسب تومان عدد کامل باشد.
- **جیبیت** یکی از نام‌های خود را به عنوان `reason` می‌پذیرد. این فیلد می‌تواند خالی باشد.
- **نکست‌پی** به نام صاحب حساب نیاز دارد که با نام `name` در `extra` نوشته می‌شود. شناسه فقط می‌تواند حروف انگلیسی، رقم، `-` و `_` داشته باشد. کارمزد از موجودی شما برداشته می‌شود و کل مبلغ به مقصد می‌رسد.
- **آقای پرداخت** مبلغ را بر حسب تومان کامل و از ۵٬۰۰۰ تومان به بالا می‌پذیرد.

<a name="payout-status-fa"></a>

### پیگیری واریز

بانک‌ها پول را در چرخه‌های زمانی جابه‌جا می‌کنند، بنابراین واریز مدتی `pending` می‌ماند. وضعیت آن را از یک job بررسی کنید:

</div>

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

<div dir="rtl">

| وضعیت | معنی |
| --- | --- |
| `pending` | پول در راه است |
| `paid` | پول رسیده است. بانک هنوز ممکن است آن را برگرداند، مثلاً از یک حساب بسته، و در این صورت واریز `failed` می‌شود |
| `canceled` | خودتان واریز را لغو کرده‌اید |
| `failed` | پول ارسال نشده یا برگشته است |
| `unknown` | پاسخ نرسیده یا فقط بخشی از آن رسیده است |

- **نکست‌پی** فقط وضعیت واریزی را که رسیده باشد مستند کرده است. پیش از آن `unknown_result` می‌گیرید، عبارت خود درگاه در `bank_code` می‌آید و وضعیت واریز تغییر نمی‌کند. اگر این حالت بیش از یک یا دو روز طول کشید، پنل نکست‌پی را بررسی کنید.
- **آقای پرداخت** شناسه‌ی شما را ذخیره نمی‌کند، بنابراین نمی‌تواند واریزی را که پاسخ آن نرسیده است پیدا کند.

### وقتی پاسخ واریز نمی‌رسد

> [!WARNING]
> پس از `unknown` پول را دوباره ارسال نکنید. چند دقیقه صبر کنید و ابتدا وضعیت را بررسی کنید.

اگر وضعیت `failed` یا `canceled` بود، یک واریز با شناسه‌ی جدید ارسال کنید. اگر `unknown` ماند یا ارائه‌دهنده آقای پرداخت است، پنل ارائه‌دهنده را بررسی کنید.

پکیج هیچ‌وقت یک واریز را دو بار ارسال نمی‌کند. اگر واریز `tracking_code` داشته باشد یا `pending` نباشد، خطای `invalid_state` می‌گیرید. اگر دو درخواست یک شناسه را بفرستند، درخواست دوم پاسخ اول را می‌گیرد، یا اگر آن پاسخ نرسیده باشد، خطای `unknown_result`. پکیج این را ۳۰ روز در کش به یاد دارد. پس واریز را با شناسه‌ی آن پیش از ارسال ذخیره کنید و وقتی job دوباره اجرا می‌شود، همان شناسه را بفرستید. پکیج واریزها را در جدول‌های خود ذخیره نمی‌کند، پس خودتان آن‌ها را ذخیره کنید. هر عملیات یک ایونت دارد: `PayoutEvent` در Go و `PayoutFinished` در Rust و PHP.

<a name="statuses-fa"></a>

## وضعیت‌های پرداخت

هر پرداخت یکی از این وضعیت‌ها را دارد:

| وضعیت | معنی | اقدام شما |
| --- | --- | --- |
| `pending` | مشتری هنوز برنگشته است | صبر کنید یا از یک job تایید کنید |
| `verified` | پرداخت تایید شده، اما تسویه نشده است | آن را تسویه کنید |
| `paid` | پرداخت کامل است | سفارش را تحویل دهید |
| `canceled` | مشتری منصرف شده است | تلاش دوباره را پیشنهاد دهید |
| `failed` | مشتری پرداخت نکرده است | تلاش دوباره را پیشنهاد دهید |
| `unknown` | پاسخ درگاه نرسیده است | به مشتری بگویید پرداخت در حال بررسی است و [دوباره تایید کنید](#lost-fa) |
| `reversed` | پرداخت لغو شده است | کاری لازم نیست |
| `refund_pending` | درگاه درخواست استرداد را پذیرفته است | وضعیت استرداد را بعداً بگیرید |
| `refunded` | پول به مشتری برگشته است | کاری لازم نیست |

برای بررسی رسیدن پول، `payment.Paid()`، `payment.paid()` یا `$payment->paid()` را فراخوانی کنید. نتیجه برای `verified` و `paid` برابر true است.

<a name="errors-fa"></a>

## مدیریت خطاها

همه‌ی عملیات یک نوع خطا دارند که کد پکیج و کد خود درگاه را با هم دارد:

</div>

```go
payment, err := pardakht.Verify(ctx, payment, callback)
if failed, ok := errors.AsType[*pardakht.Error](err); ok {
	failed.Code        // pardakht.InvalidIP
	failed.Status      // وضعیت فعلی پرداخت؛ payment.Status هم همین است
	failed.BankCode    // کد خود درگاه
	failed.BankMessage // پیام خود درگاه
}
```

```rust
if let Err(error) = verify(&payment, callback).await {
    error.code; // Code::InvalidIp
    error.status; // وضعیت فعلی پرداخت؛ کل آن در error.payment است
    error.bank_code; // کد خود درگاه
    error.bank_message; // پیام خود درگاه
}
```

```php
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\PaymentException;

try {
    $payment = Pardakht::verify($payment, $request);
} catch (PaymentException $e) {
    $e->reason;      // Code::InvalidIp
    $e->status;      // وضعیت فعلی پرداخت؛ کل آن در $e->payment است
    $e->bankCode;    // کد خود درگاه
    $e->bankMessage; // پیام خود درگاه
}
```

<div dir="rtl">

### کدهای خطا

| کدها | علت |
| --- | --- |
| `invalid_ip`، `invalid_merchant`، `invalid_merchant_or_ip`، `invalid_credentials`، `merchant_inactive`، `not_allowed`، `invalid_callback_url` | **حساب یا تنظیمات شما.** یک نفر باید آن را درست کند |
| `invalid_request`، `amount_out_of_range`، `duplicate_order`، `too_many_requests`، `unsupported` | **درخواست.** پولی برداشت نشده است |
| `canceled`، `not_paid`، `payer_mismatch`، `customer_not_eligible` | **مشتری.** پرداخت نکرده، کارت او متعلق به [پرداخت‌کننده](#payer-fa) نیست یا سرویس اعتباری او را نپذیرفته است |
| `payment_not_found`، `callback_mismatch`، `amount_mismatch`، `verify_expired`، `invalid_state`، `in_progress` | **پرداخت.** در وضعیتی نیست که این عملیات انجام شود. پس از `verify_expired` پول به مشتری برمی‌گردد |
| `refund_not_allowed`، `refund_expired`، `refund_exceeds_payment`، `refund_not_found`، `refund_failed` | **استرداد.** درگاه آن را رد کرده یا پیدا نکرده است |
| `not_found`، `insufficient_balance` | **استعلام یا واریز.** ارائه‌دهنده چیزی با این شماره ندارد یا موجودی حساب شما نزد آن کافی نیست |
| `gateway_error`، `gateway_unreachable`، `unknown_result`، `unknown_error` | **درگاه.** پس از `gateway_unreachable` چیزی تغییر نکرده است. پس از بقیه، ممکن است پرداخت تغییر کرده باشد |

اگر پکیج کدی را نشناسد، `unknown_error` را همراه کد و پیام خود درگاه می‌گیرید.

<a name="lost-fa"></a>

## پاسخ نرسیده

اگر پاسخ تایید نرسد، ممکن است پول جابه‌جا شده باشد. در این حالت وضعیت `unknown` است، نه `failed`. هر چند دقیقه یک job اجرا کنید که پرداخت‌های `pending` و `unknown` را دوباره تایید کند:

</div>

```go
// هر چند دقیقه، برای پرداخت‌های pending یا unknown:
payment, err := pardakht.Verify(ctx, order.Payment.V, nil)
```

```rust
// هر چند دقیقه، برای پرداخت‌های pending یا unknown:
let result = verify(&payment, None).await;
```

```php
// هر چند دقیقه، برای پرداخت‌های pending یا unknown:
$payment = Pardakht::verify($order->payment, null);
```

<div dir="rtl">

تکرار این کار خطری ندارد. در درگاه‌هایی که تایید دوم خطا می‌دهد، پکیج ابتدا وضعیت را می‌گیرد. پس از حدود یک ساعت متوقف شوید و پرداخت‌هایی را که هنوز `unknown` هستند به بررسی یک نفر بسپارید. اگر پکیج پرداخت‌ها را ذخیره می‌کند، می‌توانید آن‌ها را [در جدول پکیج پیدا کنید](#open-fa). پرداختی که مشتری آن برنگشته است تا پایان مهلت خود `in_progress` می‌دهد.

بعضی درگاه‌ها بدون callback نمی‌توانند پرداخت را تایید کنند، چون شماره‌ی لازم فقط در callback است: سامان، ملت، ایران‌کیش، سپهر، پی‌پینگ، پی‌استار، بیت‌پی، پارس‌پال، سپرده، دیجی‌پی و اعتبارینو. در این درگاه‌ها، پرداختی را که تایید ناموفق برمی‌گرداند ذخیره کنید، مانند مثال بخش [دریافت پرداخت](#pay-fa). پس از آن، job می‌تواند پرداخت را تمام کند. در ایران‌کیش، وضعیت هم این شماره را برمی‌گرداند.

<a name="logs-fa"></a>

## لاگ

هر callback، درخواست و عملیات یک خط در لاگ با فیلدهای جداگانه دارد:

</div>

```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```

<div dir="rtl">

- نتیجه‌ی `unknown` با سطح error، مشکل حساب یا درخواست شما با سطح warning و پرداخت نکردن مشتری با سطح info ثبت می‌شود.
- برای ثبت متن درخواست‌ها و پاسخ‌ها، `PARDAKHT_LOG_BODIES=true` را تنظیم کنید.
- کلید، توکن، رمز، آدرس و نام هیچ‌وقت در لاگ نمی‌آیند. از کارت و شماره‌ی موبایل فقط رقم‌های اول و آخر می‌ماند.
- در PHP، با `PARDAKHT_LOG_CHANNEL` می‌توانید این خط‌ها را به یک کانال جداگانه بفرستید.

<a name="events-fa"></a>

## ایونت‌ها

هر عملیات در پایان یک ایونت دارد، چه موفق باشد و چه ناموفق. ایونت شامل نام عملیات، پرداخت، استرداد، خطا و مدت زمان است:

</div>

```go
func RecordPayment(ctx context.Context, e pardakht.Event) error {
	if e.Operation == pardakht.OpVerify && e.Err == nil {
		// پرداخت e.Payment انجام شده است.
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
        // پرداخت event.payment انجام شده است.
    }
}
```

```php
Event::listen(function (OperationFinished $event) {
    if ($event->operation === Operation::Verify && $event->error === null) {
        // پرداخت $event->payment انجام شده است.
    }
});
```

<div dir="rtl">

اگر listener خطا بدهد، خطای آن در لاگ می‌آید و پرداخت تغییری نمی‌کند.

<a name="store-fa"></a>

## ذخیره‌ی پرداخت‌ها

پکیج می‌تواند هر پرداخت را در جدول `pardakht_payments` و هر عملیات را همراه کد بانک در جدول `pardakht_events` نگه دارد. از این جدول‌ها برای پشتیبانی و گزارش استفاده کنید. کد شما همچنان با پرداختی کار می‌کند که در سفارش ذخیره شده است.

<a name="tables-fa"></a>

### ساختن جدول‌ها

مایگریشن‌ها را در برنامه‌ی خود منتشر کنید، در صورت نیاز آن‌ها را تغییر دهید و `migrate` را اجرا کنید:

</div>

```sh go
laravel pardakht:publish migrations
```

```sh rust
laravel pardakht:publish migrations
```

```sh php
php artisan vendor:publish --tag=pardakht-migrations
```

<div dir="rtl">

در Go، خط‌هایی را که دستور نمایش می‌دهد به `All` در `database/migrations/migrations.go` اضافه کنید. در Rust، برنامه را دوباره build کنید. فایلی که از قبل وجود داشته باشد تغییر نمی‌کند، پس بعد از به‌روزرسانی پکیج دستور را دوباره اجرا کنید تا مایگریشن‌های جدید اضافه شوند.

در Go، مقدار `DATABASE_URL` برای سرور MariaDB با `mariadb://` شروع می‌شود، نه با `mysql://`.

سپس `PARDAKHT_STORE=true` را تنظیم کنید. در Rust این feature را هم فعال کنید:

</div>

```sh
cargo add laravel-pardakht --features store
```

<div dir="rtl">

### خواندن سابقه‌ی یک پرداخت

پرداخت ذخیره‌شده و ایونت‌های آن را به ترتیب می‌توانید بخوانید:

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

<a name="open-fa"></a>

### پیدا کردن پرداخت‌های باز

job مربوط به [پاسخ نرسیده](#lost-fa) می‌تواند پرداخت‌های خود را در این جدول پیدا کند. جدول برای این کوئری ایندکس دارد، پس با میلیون‌ها پرداخت هم سریع می‌ماند:

</div>

```go
hourAgo := time.Now().Add(-time.Hour)
ids, err := db.Table("pardakht_payments").
	WhereIn("status", []string{"pending", "unknown"}).
	WhereGt("updated_at", hourAgo).
	WhereGt("created_at", hourAgo).
	Pluck[string](ctx, "payment_id")
```

```rust
use laravel::db::{self, col};
use laravel::time::ToSpan;

let hour_ago = laravel::now() - 1.hour();
let ids: Vec<String> = db::table("pardakht_payments")
    .filter(col("status").is_in(["pending", "unknown"]))
    .filter(col("updated_at").gt(&hour_ago) & col("created_at").gt(&hour_ago))
    .pluck("payment_id")
    .await?;
```

```php
$ids = DB::table('pardakht_payments')
    ->whereIn('status', ['pending', 'unknown'])
    ->where('updated_at', '>', now()->subHour())
    ->where('created_at', '>', now()->subHour())
    ->pluck('payment_id');
```

<div dir="rtl">

سپس هر پرداخت را مانند بخش [پاسخ نرسیده](#lost-fa) تایید کنید. پرداختی را به کار ببرید که در سفارش ذخیره شده است. اگر سفارش آن را ندارد، از پرداختی که `find` برمی‌گرداند استفاده کنید.

### پاک کردن ایونت‌های قدیمی

پکیج هیچ ردیفی را پاک نمی‌کند. اگر به ایونت‌های قدیمی نیاز ندارید، آن‌ها را روزی یک بار پاک کنید:

</div>

```go
_, err := db.Table("pardakht_events").WhereLt("created_at", time.Now().AddDate(-1, 0, 0)).Delete(ctx)
```

```rust
db::table("pardakht_events").filter(col("created_at").lt(laravel::now() - 1.year())).delete().await?;
```

```php
DB::table('pardakht_events')->where('created_at', '<', now()->subYear())->delete();
```

<div dir="rtl">

ایونت‌ها را دست‌کم تا زمانی نگه دارید که ممکن است پرداختی را مسترد کنید. اگر جدول از قبل بزرگ شده است، بار اول هر بار یک ماه را پاک کنید.

</div>

<div dir="rtl">

<a name="fake-fa"></a>

## تست

درگاه `fake` پرداخت را بدون بانک انجام می‌دهد. مشتری بلافاصله برمی‌گردد و پرداخت انجام شده است. اگر سفارش `payer` داشته باشد، پرداخت‌کننده همان شخص است. این درگاه در محیط production کار نمی‌کند.

### استفاده از درگاه fake

</div>

```go
import (
	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/fake"
)

pardakht.New(fake.New())
```

```rust
use laravel_pardakht::{PardakhtServiceProvider, gateways::Fake};

PardakhtServiceProvider::new().gateway(Fake::default())
```

```sh php
# .env
PARDAKHT_FAKE=true
```

<div dir="rtl">

### شبیه‌سازی خطا

برای آزمایش رفتار برنامه هنگام خطا، یک کد خطا به درگاه fake بدهید. هر تایید با همان کد ناموفق می‌شود:

</div>

```go
pardakht.New(&fake.Gateway{Fails: pardakht.UnknownResult})
```

```rust
use laravel_pardakht::Code;

PardakhtServiceProvider::new()
    .gateway(Fake { fails: Some(Code::UnknownResult), ..Default::default() })
```

```php
use Negahi\Pardakht\Code;

config(['pardakht.gateways.fake.fails' => Code::UnknownResult]);
```

<div dir="rtl">

پکیج درخواست‌ها را با HTTP client لاراول ارسال می‌کند، بنابراین از fakeهای خود آن هم می‌توانید استفاده کنید.

<a name="own-fa"></a>

## درگاه دلخواه

اگر درگاه شما در پکیج نیست، می‌توانید آن را اضافه کنید. قفل، لاگ، ایونت و وضعیت‌های پکیج برای آن هم کار می‌کنند.

### نوشتن درگاه

هر درگاه سه متد دارد. `info` آن را معرفی می‌کند، `start` پرداخت را شروع می‌کند و `verify` پرداخت را تایید می‌کند:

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

### ثبت درگاه

در Go و Rust، درگاه را به فهرست درگاه‌های برنامه اضافه کنید. در PHP، یک مورد به `gateways` در `config/pardakht.php` اضافه کنید و کلاس خود را به عنوان `driver` آن بنویسید. درگاه زمانی فعال است که تنظیمات `REQUIRED` مقدار داشته باشند.

برای [حساب‌های دیتابیس](#accounts-fa):

- در Go، آن را به map خروجی `drivers.All()` اضافه کنید.
- در Rust، متد `.driver("mybank", |name| MyBank { name, ..Default::default() })` را فراخوانی کنید. `info` باید همان نام را برگرداند.
- در PHP، کلاس خود را به عنوان `driver` حساب بنویسید.

### پشتیبانی از عملیات دیگر

برای استرداد، لغو، وضعیت، استعلام و واریز، interface مربوط را در Go و PHP یا متد مربوط از trait را در Rust پیاده‌سازی کنید. اگر بانک شما به فرم POST نیاز دارد، `redirect_fields` را پر کنید تا `redirect` صفحه‌ی آن را بسازد. اگر درگاه شما [پرداخت‌کننده](#payer-fa) را بررسی می‌کند، بررسی‌ها را در `payer_checks` متد `info` بنویسید.

<a name="settings-fa"></a>

## تنظیمات

این متغیرها را در `.env` تنظیم کنید. متغیرهای هر درگاه در بخش [درگاه‌ها](#gateways-fa) آمده است:

| متغیر | پیش‌فرض | توضیح |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | اولین درگاهی که مبلغ را می‌پذیرد | درگاه سفارشی که درگاه آن مشخص نشده است |
| `PARDAKHT_TIMEOUT` | `30` | حداکثر ثانیه برای هر درخواست |
| `PARDAKHT_LOG_BODIES` | `false` | متن درخواست‌ها و پاسخ‌ها را در لاگ ثبت می‌کند |
| `PARDAKHT_STORE` | `false` | پرداخت‌ها و ایونت‌ها را در [دو جدول](#store-fa) ذخیره می‌کند |
| `PARDAKHT_FAKE` | `false` | فقط در PHP. درگاه `fake` را فعال می‌کند |
| `PARDAKHT_LOG_CHANNEL` | کانال لاراول | فقط در PHP. کانال لاگ |
| `PARDAKHT_CACHE_STORE` | کش لاراول | فقط در PHP. محل کش |

در PHP می‌توانید فایل تنظیمات را منتشر کنید:

</div>

```sh
php artisan vendor:publish --tag=pardakht-config
```

<div dir="rtl">

[حساب‌های دیتابیس](#accounts-fa) بر درگاه‌های تنظیمات اولویت دارند.

<a name="live-fa"></a>

## آماده‌سازی برای محیط واقعی

این مراحل را برای هر درگاه جدید انجام دهید:

1. مبلغ کمی را با یک کارت واقعی پرداخت کنید و آن را در پنل درگاه پیدا کنید.
2. یک پرداخت را لغو کنید و callback یک پرداخت موفق را دو بار باز کنید.
3. آی‌پی سرور و دامنه‌ی خود را در پنل درگاه ثبت کنید.
4. اگر چند سرور دارید، از یک کش مشترک مانند Redis استفاده کنید. پکیج قفل‌ها، توکن‌های دسترسی و استردادهای ارسال‌شده را در آن نگه می‌دارد، پس تا وقتی استرداد باز دارید آن را خالی نکنید. کش `database` لاراول در PHP، ردیف منقضی‌شده‌ای را که دیگر خوانده نشود پاک نمی‌کند. اگر از آن استفاده می‌کنید، روزی یک بار ردیف‌هایی از `cache` را که `expiration` آن‌ها گذشته است پاک کنید.
5. برای پرداخت‌های `pending` و `unknown`، [job](#lost-fa) را اجرا کنید.

اگر درگاه پاسخی داد که در مستندات آن نیست، لطفاً [یک issue باز کنید](https://github.com/spirket/laravel-pardakht/issues) و خط لاگ را در آن بنویسید.

<a name="migrate-fa"></a>

## مهاجرت از shetabit/payment

اگر برنامه‌ی شما از `shetabit/payment` یا `shetabit/multipay` استفاده می‌کند، می‌توانید آن را مرحله‌به‌مرحله منتقل کنید. هر دو پکیج هم‌زمان نصب می‌شوند، چون نام فایل تنظیمات، facade و کلاس‌هایشان با هم فرق دارد.

### انتقال تنظیمات

این پکیج را نصب کنید و کلیدهای خود را از `config/payment.php` به `.env` ببرید. نام درگاه یا کلید در این درگاه‌ها متفاوت است:

| درگاه | نام در multipay | کلید در multipay | متغیر در این پکیج |
| --- | --- | --- | --- |
| `zarinpal` | `zarinpal` | `merchantId` | `ZARINPAL_MERCHANT_ID` |
| `zibal` | `zibal` | `merchantId` | `ZIBAL_MERCHANT` |
| `mellat` | `behpardakht` | `terminalId`، `username`، `password` | `MELLAT_TERMINAL_ID`، `MELLAT_USERNAME`، `MELLAT_PASSWORD` |
| `saman` | `sep` | `terminalId` | `SAMAN_TERMINAL_ID` |
| `parsian` | `parsian` | `merchantId` | `PARSIAN_PIN` |
| `pasargad` | `pasargad` | `userName`، `password`، `terminalCode` | `PASARGAD_USERNAME`، `PASARGAD_PASSWORD`، `PASARGAD_TERMINAL_NUMBER` |
| `irankish` | `irankish` | `terminalId`، `acceptorId`، `password`، `pubKey` | `IRANKISH_TERMINAL_ID`، `IRANKISH_ACCEPTOR_ID`، `IRANKISH_PASSWORD`، `IRANKISH_PUBLIC_KEY` |
| `jibit` | `jibit` | `apiKey`، `apiSecret` | `JIBIT_API_KEY`، `JIBIT_SECRET_KEY` |
| `vandar` | `vandar` | `merchantId` | `VANDAR_API_KEY` |
| `payping` | `payping` | `merchantId` | `PAYPING_TOKEN` |
| `nextpay` | `nextpay` | `merchantId` | `NEXTPAY_API_KEY` |
| `shepa` | `shepa` | `merchantId` | `SHEPA_API_KEY` |
| `parspal` | `parspal` | `merchantId` | `PARSPAL_API_KEY` |
| `bitpay` | `bitpay` | `api_token` | `BITPAY_API_KEY` |
| `etebarino` | `etebarino` | `merchantId`، `terminalId` | `ETEBARINO_MERCHANT_CODE`، `ETEBARINO_TERMINAL_CODE` |

نام کلیدهای درگاه‌های دیگر همان است، مانند `SADAD_TERMINAL_ID` برای `terminalId`. فهرست کامل در بخش [درگاه‌ها](#gateways-fa) آمده است. برای ایران‌درگاه باید از پنل آن یک توکن جدید بگیرید. درگاهی که در این پکیج نیست، مانند `atipay` یا `paypal`، می‌تواند روی پکیج قبلی بماند یا آن را [خودتان اضافه کنید](#own-fa).

### تغییر کد شروع

واحد مبلغ در multipay را مقدار `currency` همان درگاه در `config/payment.php` تعیین می‌کند که برای بعضی درگاه‌ها تومان و برای بعضی ریال است. در این پکیج واحد در خود کد نوشته می‌شود. پیش از نوشتن `toman` یا `rial` آن تنظیم را ببینید:

</div>

```php
// قبل
$invoice = (new Invoice)->amount(250_000);

return Payment::via('zarinpal')
    ->callbackUrl(route('payments.callback', $order))
    ->purchase($invoice, fn ($driver, $transactionId) => $order->update(['transaction_id' => $transactionId]))
    ->pay()
    ->render();
```

```php
// بعد
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order as PaymentOrder;

$payment = Pardakht::start(new PaymentOrder(
    id: (string) Str::ulid(),
    amount: Money::toman(250_000),
    callbackUrl: route('payments.callback', $order),
    gateway: 'zarinpal',
));
$order->update(['payment' => $payment]);

return Pardakht::redirect($payment);
```

<div dir="rtl">

کل پرداخت را ذخیره کنید، نه فقط شناسه‌ی تراکنش را. برای آن یک [ستون JSON](#pay-fa) به نام `payment` به جدول خود اضافه کنید. به جای `toJson()`، مقدارهای [`redirectUrl` و `redirectFields`](#spa-fa) را به فرانت‌اند بدهید.

### تغییر کد تایید

</div>

```php
// قبل
try {
    $receipt = Payment::via('zarinpal')->amount(250_000)->transactionId($order->transaction_id)->verify();
    $code = $receipt->getReferenceId();
} catch (InvalidPaymentException $e) {
    $error = $e->getMessage();
}
```

```php
// بعد
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\PaymentException;

$payment = $order->payment;
try {
    $payment = Pardakht::verify($payment, $request);
    $payment = Pardakht::settle($payment);
} catch (PaymentException $e) {
    $payment = $e->payment ?? $payment;
}
$order->update(['payment' => $payment]);

if ($payment->paid()) {
    $code = $payment->trackingCode;
}
```

<div dir="rtl">

درگاه و مبلغ در خود پرداخت هست و لازم نیست آن‌ها را دوباره بنویسید. متد `verify` اطلاعات callback را هم با پرداخت مقایسه می‌کند. متد `settle` در درگاه‌هایی که به آن نیاز ندارند کاری نمی‌کند. نمونه‌ی کامل در بخش [دریافت پرداخت](#pay-fa) آمده است.

| multipay | این پکیج |
| --- | --- |
| `getReferenceId()` | `$payment->trackingCode` |
| `getDetails()` | `$payment->card`، `$payment->reference` و `$payment->meta` |
| `PurchaseFailedException`، `InvalidPaymentException` | `PaymentException`، با [کدهای یکسان](#errors-fa) برای همه‌ی درگاه‌ها در `$e->reason` |
| `PreviouslyVerifiedException` | خطایی رخ نمی‌دهد: پرداخت انجام شده است و `$payment->alreadyVerified` مقدار `true` دارد |
| `TimeoutException` | `PaymentException`، و وضعیت پرداخت `unknown` است |
| `refund($amount)` | `Pardakht::refund($payment, new Refund('r-1001', $amount))` |
| `cancel()` | `Pardakht::reverse($payment)` |
| `inquiry()` | `Pardakht::status($payment)` |
| `InvoicePurchasedEvent`، `InvoiceVerifiedEvent` | [`OperationFinished`](#events-fa) |
| درایور `local` | [درگاه `fake`](#fake-fa) |

> [!WARNING]
> ممکن است پرداختی که وضعیت `unknown` دارد انجام شده باشد. به مشتری نگویید که پرداخت ناموفق بود و آن را از یک job [دوباره تایید کنید](#lost-fa).

### پرداخت‌های باز

پرداختی که با پکیج قبلی شروع شده است باید با همان پکیج تایید و مسترد شود، چون این پکیج اطلاعات آن را ندارد. این مراحل را انجام دهید:

1. برای callback جدید یک مسیر جدا بسازید و مسیر قبلی را نگه دارید.
2. همه‌ی پرداخت‌های تازه را با این پکیج شروع کنید.
3. وقتی پرداخت‌های قبلی تمام شدند و دیگر به استرداد آن‌ها نیاز نداشتید، مسیر قبلی را حذف کنید و `composer remove shetabit/payment` را اجرا کنید.

<a name="upgrade-fa"></a>

## به‌روزرسانی

همه‌ی تغییرات در [changelog](https://github.com/spirket/laravel-pardakht/blob/main/CHANGELOG.md) آمده است. این نسخه‌ها به تغییر در برنامه‌ی شما نیاز دارند:

### به‌روزرسانی به 0.9.2

- **ذخیره‌ی پرداخت‌ها:** اگر از `PARDAKHT_STORE=true` استفاده می‌کنید، [مایگریشن‌ها را دوباره منتشر](#tables-fa) و اجرا کنید. یک مایگریشن جدید دو ایندکس اضافه می‌کند و فایلی که دارید تغییری نمی‌کند. اگر در PostgreSQL میلیون‌ها پرداخت دارید، آن را در ساعتی خلوت اجرا کنید، چون تا پایان کار جلوی نوشتن در جدول‌ها را می‌گیرد.
- **استرداد:** به هر استرداد یک پرداخت شناسه‌ی جدا بدهید. استرداد دوم با همان شناسه ارسال نمی‌شود و پاسخ اولی را می‌گیرد. پس از `unknown`، وضعیت استرداد را بپرسید.
- **واریز:** واریزی که درخواست دیگری در حال ارسال آن است `in_progress` می‌گیرد و وضعیتش تغییر نمی‌کند. پیش‌تر `failed` می‌شد.

### به‌روزرسانی به 0.9

- **ذخیره‌ی پرداخت‌ها:** اگر از `PARDAKHT_STORE=true` استفاده می‌کنید، [مایگریشن را منتشر کنید](#tables-fa). نام فایل را تغییر ندهید تا دیتابیسی که جدول‌ها را دارد دوباره آن‌ها را نسازد.
- **درگاه پیش‌فرض:** بدون `PARDAKHT_GATEWAY`، سفارشی که درگاه ندارد به اولین درگاهی می‌رود که مبلغ را می‌پذیرد.
- **Go:** نام interface درگاه‌هایی که واریز دارند `PayoutSender` شده است. `Payer` اکنون شخص پرداخت‌کننده است.
- **درگاه دلخواه:** شماره‌ی موبایل را در Go از `order.Mobile()` و در Rust و PHP از `order.mobile()` بخوانید. این متد شماره‌ی موبایل پرداخت‌کننده را هم در نظر می‌گیرد.

### به‌روزرسانی به 0.4

- **ایران‌درگاه:** در پنل آن یک توکن بسازید و `IRANDARGAH_TOKEN` را به جای `IRANDARGAH_MERCHANT_ID` تنظیم کنید. نام فیلد در کد `Token` یا `token` است. در PHP، اگر `config/pardakht.php` را منتشر کرده‌اید، `merchant_id` را در آن به `token` تغییر دهید. زمانی به‌روزرسانی کنید که پرداخت بازی ندارید، چون ممکن است پرداختی که پیش از آن شروع شده است تایید نشود.

## مجوز

یکی از پکیج‌های [اسپرکت](https://spirket.github.io/fa/)، ساخته‌ی [مرتضی نگهی](https://github.com/m-negahi). [MIT](LICENSE).

</div>
