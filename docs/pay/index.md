# Take a payment in Laravel through an Iranian gateway

Start a payment, send the customer to the gateway, and verify the payment when they come back.

A payment takes two requests. The first one starts the payment and sends the customer to the gateway. The second one is the callback: the customer comes back, and you verify the payment.

## Preparing the order

Add a nullable JSON column to your orders, and cast it to a payment. In this guide, the column is named `payment`:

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

## Starting a payment

Start the payment, save it with the order, and send the customer to the gateway:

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

> [!NOTE]
> Use a new `id` for each try. Most gateways refuse an ID that they have already seen.

## Verifying the payment

When the customer comes back, verify the payment that you saved. The money isn't yours until you verify it. Then settle the payment. Some gateways need this step to finish, and at the others it does nothing, so call it every time:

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
> Never read an amount or an ID from the callback. The package compares the callback with the payment that you saved, and refuses a callback that belongs to another payment.

The customer can open the callback twice. The payment then has `already_verified`, but only your application knows whether it delivered the order. To deliver once, mark the order as paid in one query with `where paid_at is null`, and deliver only if that query changed a row.

## Registering the routes

Some gateways send the customer back with a `POST` request from their own site. The callback must accept both `GET` and `POST`, and it must skip the CSRF check:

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

> [!WARNING]
> Don't put the callback behind a login. Browsers don't send the session cookie with a `POST` request from another site.

## Redirecting from an SPA

For Vue, React, or a mobile application, return `redirect_url` and `redirect_fields` to the client. Both are part of the stable API:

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

If the payment has fields, the browser must post them as a form. Otherwise, it opens the address:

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

- Submit the form from the page itself and not with `fetch`, because the customer must go to the gateway.
- Every value in `redirect_fields` is a string. Don't change the names.
- Return only these two values to the browser, and not the whole payment.
- The callback is still a route on your server. After you verify the payment, redirect the customer to a page of the SPA.

## Payment fields

As JSON, a payment has these fields:

| Field | Description |
| --- | --- |
| `id`, `gateway`, `amount` | Your ID, the gateway's name, and the amount in rials |
| `status` | One of the [statuses](../statuses/index.md) |
| `token` | The gateway's ID of the payment |
| `tracking_code` | The number to show to the customer |
| `reference` | The bank's reference number, if the gateway returns it |
| `card` | The card number, with its middle digits hidden |
| `card_hash` | The SHA-256 of the card number, if the gateway returns it |
| `payer_matched` | `yes`, `no`, or `unknown`, if the order has a [payer](../payer/index.md) |
| `payer` | The checks of the gateway, and the hashes that verify compares |
| `already_verified` | True if an earlier call verified the payment |
| `redirect_url`, `redirect_fields` | Where the customer pays |
| `meta` | Data that the gateway needs later |

Go and Rust use the same fields in their own naming style. In PHP, they are properties such as `$payment->trackingCode`.

## Saving payments and other results

The package returns typed objects: a payment, a refund, a payout, and the answer of each inquiry. You may save each of them in a JSON column and read it back as the same object:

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

Save the whole payment, because later actions such as a refund need all of it. To search by one field, such as the tracking code, copy it to its own column, or let the package [store the payments](../stored/index.md).

