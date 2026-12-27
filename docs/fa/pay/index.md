# دریافت پرداخت در لاراول با درگاه ایرانی

پرداخت را شروع کنید، مشتری را به درگاه بفرستید و پس از بازگشت او پرداخت را تایید کنید.

هر پرداخت از دو درخواست تشکیل می‌شود. درخواست اول پرداخت را شروع می‌کند و مشتری را به درگاه می‌فرستد. درخواست دوم callback است: مشتری از درگاه برمی‌گردد و شما پرداخت را تایید می‌کنید.

## آماده کردن سفارش

یک ستون JSON که می‌تواند `null` باشد به جدول سفارش‌ها اضافه کنید و آن را به نوع پرداخت cast کنید. نام این ستون در این راهنما `payment` است:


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


## شروع پرداخت

پرداخت را شروع کنید، آن را در سفارش ذخیره کنید و مشتری را به درگاه بفرستید:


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


> [!NOTE]
> برای هر تلاش یک `id` جدید بسازید. بیشتر درگاه‌ها شناسه‌ی تکراری را رد می‌کنند.

## تایید پرداخت

وقتی مشتری برمی‌گردد، همان پرداختی را که ذخیره کرده‌اید تایید کنید. تا زمانی که پرداخت را تایید نکنید، پول به شما نمی‌رسد. پس از تایید، پرداخت را تسویه کنید. بعضی درگاه‌ها بدون این مرحله پرداخت را تمام نمی‌کنند و در بقیه اثری ندارد، بنابراین همیشه آن را فراخوانی کنید:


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


> [!WARNING]
> هیچ‌وقت مبلغ یا شناسه را از callback نخوانید. پکیج callback را با پرداختی که ذخیره کرده‌اید مقایسه می‌کند و callback یک پرداخت دیگر را رد می‌کند.

مشتری می‌تواند callback را دو بار باز کند. در این حالت پرداخت `already_verified` دارد، اما فقط برنامه‌ی شما می‌داند که سفارش تحویل شده است یا نه. برای اینکه سفارش فقط یک بار تحویل شود، آن را با یک کوئری که شرط `where paid_at is null` دارد پرداخت‌شده کنید و فقط در صورتی تحویل دهید که این کوئری یک ردیف را تغییر داده باشد.

## ثبت مسیرها

بعضی درگاه‌ها مشتری را با درخواست `POST` از سایت خودشان برمی‌گردانند. مسیر callback باید هر دو متد `GET` و `POST` را بپذیرد و از بررسی CSRF معاف باشد:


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


> [!WARNING]
> مسیر callback را پشت لاگین قرار ندهید. مرورگر در درخواست `POST` از یک سایت دیگر، کوکی session را ارسال نمی‌کند.

## انتقال به درگاه از SPA

در Vue، React یا اپلیکیشن موبایل، `redirect_url` و `redirect_fields` را به کلاینت برگردانید. هر دو بخشی از API پایدار پکیج هستند:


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


اگر پرداخت فیلد داشته باشد، مرورگر باید آن‌ها را با یک فرم POST کند. در غیر این صورت فقط آدرس را باز می‌کند:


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


- فرم را از خود صفحه ارسال کنید، نه با `fetch`، چون مشتری باید به صفحه‌ی درگاه برود.
- همه‌ی مقدارهای `redirect_fields` رشته هستند. نام آن‌ها را تغییر ندهید.
- فقط همین دو مقدار را به مرورگر برگردانید، نه کل پرداخت را.
- callback همچنان یک مسیر روی سرور شماست. پس از تایید پرداخت، مشتری را از آنجا به یک صفحه‌ی SPA بفرستید.

## فیلدهای پرداخت

پرداخت به صورت JSON این فیلدها را دارد:

| فیلد | توضیح |
| --- | --- |
| `id`، `gateway`، `amount` | شناسه‌ی شما، نام درگاه و مبلغ به ریال |
| `status` | یکی از [وضعیت‌ها](../statuses/index.md) |
| `token` | شناسه‌ی پرداخت نزد درگاه |
| `tracking_code` | کد پیگیری برای نمایش به مشتری |
| `reference` | شماره‌ی مرجع بانک، اگر درگاه آن را برگرداند |
| `card` | شماره‌ی کارت، بدون رقم‌های میانی |
| `card_hash` | مقدار SHA-256 شماره‌ی کارت، اگر درگاه آن را برگرداند |
| `payer_matched` | `yes`، `no` یا `unknown`، اگر سفارش [پرداخت‌کننده](../payer/index.md) داشته باشد |
| `payer` | بررسی‌های درگاه و هش‌هایی که هنگام تایید مقایسه می‌شوند |
| `already_verified` | اگر پرداخت قبلاً یک بار تایید شده باشد، true است |
| `redirect_url`، `redirect_fields` | جایی که مشتری پرداخت می‌کند |
| `meta` | داده‌هایی که درگاه بعداً لازم دارد |

Go و Rust همین فیلدها را با سبک نام‌گذاری خودشان دارند. در PHP این فیلدها property هستند، مانند `$payment->trackingCode`.

## ذخیره‌ی پرداخت و نتیجه‌های دیگر

خروجی پکیج همیشه یک شیء با نوع مشخص است: پرداخت، استرداد، واریز و پاسخ هر استعلام. هر کدام را می‌توانید در یک ستون JSON ذخیره کنید و دوباره به شکل همان شیء بخوانید:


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


کل پرداخت را ذخیره کنید، چون عملیات بعدی مانند استرداد به همه‌ی آن نیاز دارند. برای جست‌وجو بر اساس یک فیلد، مانند کد پیگیری، آن را در یک ستون جداگانه هم نگه دارید یا ذخیره‌ی پرداخت‌ها را [به خود پکیج بسپارید](../stored/index.md).

