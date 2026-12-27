# گرفتن پرداخت در لاراول با درگاه ایرانی

پرداخت را شروع کنید، مشتری را به بانک بفرستید و وقتی برگشت آن را تأیید کنید.

هر پرداخت دو درخواست دارد: یکی آن را شروع می‌کند و مشتری را به درگاه می‌فرستد، و دیگری وقتی مشتری برگشت آن را تأیید می‌کند.

## نگه داشتن پرداخت کنار سفارش

برای سفارش‌هایتان یک ستون JSON برای پرداخت بگذارید که بتواند null باشد؛ اینجا اسمش `payment` است:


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


## شروع

پرداخت را شروع کنید، ذخیره کنید و مشتری را به درگاه بفرستید:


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


## تأیید در callback

وقتی مشتری برگشت، پرداختی را که ذخیره کرده بودید تأیید (verify) کنید. پول فقط بعد از تأیید مال شماست. تسویه (settle) پرداخت را در سرویس‌هایی که لازم دارند نهایی می‌کند و در بقیه کاری نمی‌کند، پس همیشه صدایش بزنید:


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


## آدرس‌ها

بعضی درگاه‌ها مشتری را با `POST` از سایت خودشان برمی‌گردانند. پس آدرس callback باید هر دو متد را بپذیرد و بررسی CSRF نداشته باشد:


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


## فرستادن مشتری از SPA

`redirect_url` و `redirect_fields` بخشی از API پایدار پکیج‌اند و مرورگر به چیز دیگری نیاز ندارد. `Redirect`، `redirect` و `Pardakht::redirect()` فقط کمکی برای صفحه‌هایی هستند که سرور می‌سازد. برای Vue، React یا اپلیکیشن موبایل، در پاسخ شروع پرداخت همین دو را بفرستید:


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


اگر فیلدی باشد، مرورگر باید آن‌ها را با یک فرم POST کند. اگر نباشد، فقط آدرس را باز می‌کند:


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


- فرم را از خود صفحه بفرستید، نه با `fetch`، چون مشتری باید به آنجا برود.
- همه‌ی مقدارهای `redirect_fields` متن هستند و اسم‌ها نباید عوض شوند.
- فقط همین دو را به مرورگر بفرستید، نه کل پرداخت را.
- callback همچنان یک آدرس از سرور شماست. بعد از تأیید، مشتری را از آنجا به یک صفحه‌ی SPA بفرستید.

## چهار نکته‌ی مهم

- **روی callback لاگین نخواهید.** مرورگر با `POST` از یک سایت دیگر، کوکی session را نمی‌فرستد.
- **مبلغ یا شناسه را هیچ‌وقت از callback نگیرید.** پکیج callback را با پرداختی که به آن می‌دهید مقایسه می‌کند و callback یک پرداخت دیگر را رد می‌کند.
- **سفارش را فقط یک بار تحویل دهید.** سفارش را با یک کوئری که شرط `where paid_at is null` دارد پرداخت‌شده کنید و فقط وقتی تحویل دهید که یک ردیف عوض شده باشد. مشتری می‌تواند callback را دو بار باز کند. در این حالت پرداخت `already_verified` دارد، ولی فقط سفارش شما می‌داند که تحویل شده است یا نه.
- **برای هر تلاش یک شناسه‌ی جدید بسازید.** بیشتر درگاه‌ها شناسه‌ی تکراری را رد می‌کنند.

## یک پرداخت چه چیزهایی دارد

| JSON | |
| --- | --- |
| `id`، `gateway`، `amount` | شناسه‌ی شما، اسم درگاه و مبلغ به ریال |
| `status` | یکی از [وضعیت‌ها](../statuses/index.md) |
| `token` | اسم پرداخت نزد درگاه |
| `tracking_code` | کد پیگیری که به مشتری نشان می‌دهید |
| `reference` | شماره‌ی خود بانک، اگر درگاه آن را بگوید |
| `card` | شماره‌ی کارت، با رقم‌های وسطِ پنهان |
| `card_hash` | هش SHA-256 شماره‌ی کارت، اگر درگاه آن را بگوید |
| `payer_matched` | `yes`، `no` یا `unknown`، برای سفارشی که [پرداخت‌کننده](../payer/index.md) دارد |
| `payer` | چیزی که تأیید، پرداخت‌کننده را با آن مقایسه می‌کند |
| `already_verified` | قبلاً یک بار تأیید شده است |
| `redirect_url`، `redirect_fields` | جایی که مشتری پرداخت می‌کند |
| `meta` | چیزهایی که درگاه بعداً لازم دارد |

Go و Rust همین فیلدها را به سبک خودشان دارند و در PHP به شکل `$payment->trackingCode` هستند.

## ذخیره در دیتابیس

خروجی پکیج همیشه یک شیء با نوع مشخص است، نه یک آرایه‌ی بی‌نام‌ونشان، و برای همه‌ی درگاه‌ها یکی است: پرداخت، برگشت پول، واریز و جواب هر استعلام. همه‌ی این‌ها در یک ستون JSON ذخیره می‌شوند و به همان شکل برمی‌گردند:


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


کل پرداخت را ذخیره کنید، چون کارهای بعدی به همه‌ی آن نیاز دارند. اگر می‌خواهید با بخشی از آن جست‌وجو کنید، مثلاً کد پیگیری، آن را در یک ستون جدا هم نگه دارید، یا بگذارید پکیج [پرداخت‌ها را ذخیره کند](../stored/index.md).

