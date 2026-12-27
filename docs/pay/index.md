# Take a payment in Laravel through an Iranian gateway

Start a payment, send the customer to the bank, and verify it when they come back.

A payment has two requests: one starts it and sends the customer to the gateway, and the other verifies it when the customer comes back.

## Keep the payment with the order

Give your orders a JSON column for the payment that can be null, here `payment`:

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

## Start it

Start the payment, save it, and send the customer to the gateway:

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

## Verify it in the callback

When the customer comes back, verify the payment that you saved. The money is yours only after it. Settle finishes the payment at the services that need it, and does nothing at the others, so call it every time:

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

## The routes

Some gateways send the customer back with a `POST` from their own site, so the callback needs both methods and no CSRF check:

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

## Send the customer from an SPA

`redirect_url` and `redirect_fields` are a part of the stable API, and all that a browser needs. `Redirect`, `redirect`, and `Pardakht::redirect()` are only a help for pages that the server makes. For Vue, React, or a mobile application, answer the start with these two:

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

With fields, the browser must post them as a form. Without them, it only opens the address:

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

- Send the form from the page itself, never with `fetch`, because the customer has to go there.
- Every value in `redirect_fields` is a text, and the names must stay as they are.
- Send only these two to the browser, and not the whole payment.
- The callback is still a route of your server. After verify, send the customer from there to a page of the SPA.

## Four things to remember

- **Don't ask for a login on the callback.** Browsers don't send the session's cookie with a `POST` from another site.
- **Never take an amount or an id from the callback.** The package compares the callback with the payment that you give it, and refuses the callback of another payment.
- **Deliver the order once.** Change your order from unpaid to paid in one query that has `where paid_at is null`, and deliver only when it changed a row. The customer can open the callback twice. The payment then has `already_verified`, but only your order knows whether you delivered it.
- **Use a new id for each try.** Most gateways refuse an id twice.

## What a payment has

| JSON | |
| --- | --- |
| `id`, `gateway`, `amount` | Your id, the gateway's name, and the amount in rials |
| `status` | One of the [statuses](../statuses/index.md) |
| `token` | The gateway's name for the payment |
| `tracking_code` | The number to show to the customer |
| `reference` | The bank's own number, where the gateway tells it |
| `card` | The card, with its middle digits hidden |
| `card_hash` | The SHA-256 of the card's number, where the gateway tells it |
| `payer_matched` | `yes`, `no`, or `unknown`, for an order with a [payer](../payer/index.md) |
| `payer` | What verify compares the payer with |
| `already_verified` | An earlier call verified it |
| `redirect_url`, `redirect_fields` | Where the customer pays |
| `meta` | What the gateway needs later |

Go and Rust have the same fields in their own style, and PHP has them as `$payment->trackingCode`.

## Save it in the database

What the package returns is a typed object, never a loose array, and it is the same for every gateway: a payment, a refund, a payout, and the answer of each inquiry. All of them become JSON for one column, and come back from it as the same object:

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

Save the whole payment, because later actions need all of it. To search by a part of it, such as the tracking code, keep that part in a column of its own too, or let the package [store the payments](../stored/index.md).

