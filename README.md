# Laravel Pardakht: Iranian payments and BNPL for PHP, Golang, and Rust

Payments through 24 gateways, such as Mellat, Saman, Sadad, Parsian, Pasargad, Zarinpal, Zibal, Jibit, and Vandar, and buy now, pay later with 8 services, such as SnappPay, Digipay, TorobPay, Azki Vam, and Tara, for [Laravel Go](https://github.com/laravel/go-framework), [Laravel Rust](https://github.com/laravel/rust-framework), and [Laravel for PHP](https://github.com/laravel/framework), versions 10 to 13. [راهنمای فارسی](README.fa.md)

- **One output.** Every gateway takes the same order and returns the same payment.
- **One set of errors.** About 650 codes of the gateways become 33 codes and 9 statuses. Zibal's `115` and PayPing's `166` are both `invalid_ip`, and you still get the bank's own code and message.
- **Several gateways at once**, and several accounts of one gateway, from `.env` or from your own database, with a priority and a limit for each.
- **Who paid.** Give the order a payer, and verify tells whether the money came from their card, at the gateways that can prove it.
- **Safe with money.** A second callback, two callbacks at once, a callback of another payment, a wrong amount, and a lost answer all have their own rules and tests.
- **Rials and tomans can't be mixed up**, because an amount is always `rial(...)` or `toman(...)`.
- **Full logs** of every request, without keys, tokens, or whole card numbers.
- **Inquiries and payouts** through Vandar, Jibit, and NextPay, and payouts through Aqaye Pardakht: whose card or IBAN it is, whether a mobile number belongs to a national code, who signs for a company, and money to an IBAN.
- **Your database is yours.** The package loads no migration, route, or view. Keep the payment with your order, or publish the package's two tables.
- **The same behavior in all three languages**, tested on the same requests and answers.

The list of [where each gateway comes from](#where-each-gateway-comes-from) tells which ones follow their own documentation. Start each new gateway with a small payment [before you go live](#before-you-go-live).

## Contents

[Install](#install) · [Take a payment](#take-a-payment) · [Gateways](#gateways) · [Several gateways at once](#several-gateways-at-once) · [Checkout page](#checkout-page) · [Who must pay](#who-must-pay) · [Buy now, pay later](#buy-now-pay-later) · [Refunds and other actions](#refunds-and-other-actions) · [Inquiries](#inquiries) · [Payouts](#payouts) · [Statuses](#statuses) · [Errors](#errors) · [Lost answers](#lost-answers) · [Logs](#logs) · [Events](#events) · [Stored payments](#stored-payments) · [Development and tests](#development-and-tests) · [Your own gateway](#your-own-gateway) · [Settings](#settings) · [Before you go live](#before-you-go-live)

## Install

| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-pardakht` |
| **Rust** | `cargo add laravel-pardakht` |
| **PHP** | `composer require spirket/laravel-pardakht` |

In Go and Rust, list the gateways that the application uses:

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

In PHP there is nothing to list: a gateway is active when its settings are in `.env`.

```ini
ZARINPAL_MERCHANT_ID=your-merchant-id
ZARINPAL_SANDBOX=true

TOROBPAY_CLIENT_ID=...
TOROBPAY_CLIENT_SECRET=...
TOROBPAY_USERNAME=...
TOROBPAY_PASSWORD=...
```

In Go and Rust the application doesn't start when a listed gateway misses a setting. In PHP, a gateway without any of its settings is off, and one with only some of them is an error.

## Take a payment

A payment has two requests: one starts it and sends the customer to the gateway, and the other verifies it when the customer comes back.

### Keep the payment with the order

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

### Start it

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

### Verify it in the callback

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

### The routes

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

### Send the customer from an SPA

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

### Four things to remember

- **Don't ask for a login on the callback.** Browsers don't send the session's cookie with a `POST` from another site.
- **Never take an amount or an id from the callback.** The package compares the callback with the payment that you give it, and refuses the callback of another payment.
- **Deliver the order once.** Change your order from unpaid to paid in one query that has `where paid_at is null`, and deliver only when it changed a row. The customer can open the callback twice. The payment then has `already_verified`, but only your order knows whether you delivered it.
- **Use a new id for each try.** Most gateways refuse an id twice.

### What a payment has

| JSON | |
| --- | --- |
| `id`, `gateway`, `amount` | Your id, the gateway's name, and the amount in rials |
| `status` | One of the [statuses](#statuses) |
| `token` | The gateway's name for the payment |
| `tracking_code` | The number to show to the customer |
| `reference` | The bank's own number, where the gateway tells it |
| `card` | The card, with its middle digits hidden |
| `card_hash` | The SHA-256 of the card's number, where the gateway tells it |
| `payer_matched` | `yes`, `no`, or `unknown`, for an order with a [payer](#who-must-pay) |
| `payer` | What verify compares the payer with |
| `already_verified` | An earlier call verified it |
| `redirect_url`, `redirect_fields` | Where the customer pays |
| `meta` | What the gateway needs later |

Go and Rust have the same fields in their own style, and PHP has them as `$payment->trackingCode`.

### Save it in the database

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

Save the whole payment, because later actions need all of it. To search by a part of it, such as the tracking code, keep that part in a column of its own too, or let the package [store the payments](#stored-payments).

## Gateways

Every gateway takes a payment (`start`) and confirms it (`verify`). The table shows what else you can do with each one:

- **Cancel a payment (`reverse`)** gives the customer all of the money back soon after the payment, for example when the goods are gone.
- **Give money back (`refund`)** works later too, for all or a part of the money, for example when the customer returns something.
- **Ask about a payment (`status`)** tells whether it was paid, and changes nothing. Use it when an answer got lost.

In the table:

- **✓** you can do it with the package. The text beside it is the gateway's limit.
- **Not in the package** the gateway has it, but you do it in the gateway's panel or with its own API. Its documentation isn't public, it needs what a payment doesn't have, or we haven't added it yet.
- **—** the gateway's own documentation doesn't have it.
- **?** we didn't find the gateway's full documentation, so it may have this. Ask the gateway.

| Gateway | Cancel a payment | Give money back | Ask about a payment | More |
| --- | --- | --- | --- | --- |
| **Banks** | | | | |
| `saman` | ✓ Up to 50 minutes | — | — | — |
| `mellat` | ✓ Before settle, up to 3 hours | ✓ All or a part, after settle | ✓ | ✓ Settle |
| `parsian` | ✓ | Not in the package | ? | ? |
| `sadad` | ? | Not in the package | ? | ? |
| `pasargad` | ✓ Before verify | Not in the package | ✓ | — |
| `irankish` | ✓ Only the same day | — | ✓ | — |
| `asanpardakht` | ✓ Before settle | — | — | ✓ Settle |
| `sepehr` | ✓ | ? | ? | ? |
| **Facilitators** | | | | |
| `zarinpal` | ✓ Up to 30 minutes | ✓ All or a part | ✓ | — |
| `zibal` | — | ✓ All or a part | ✓ | — |
| `jibit` | ✓ Only for some accounts | ✓ All or a part | ✓ | ✓ Inquiries, payouts |
| `vandar` | — | ✓ All or a part | ✓ | ✓ Inquiries, payouts |
| `payping` | ✓ Up to 30 minutes | — | ✓ | — |
| `nextpay` | ✓ Up to 20 minutes | — | — | ✓ Inquiries, payouts |
| `aqayepardakht` | — | — | ✓ | ✓ Payouts |
| `novinopay` | — | — | — | — |
| `sepal` | — | — | ✓ | — |
| `paystar` | — | — | ✓ | — |
| `bitpay` | ? | ? | ? | ? |
| `shepa` | — | ✓ All or a part | — | — |
| `parspal` | — | — | ✓ | — |
| `irandargah` | — | Not in the package | ✓ | — |
| `payfa` | ? | ? | ? | ? |
| `sepordeh` | — | — | ✓ Up to 24 hours | — |
| **Buy now, pay later (BNPL)** | | | | |
| `digipay` | — | ✓ All or a part | — | ✓ Deliver |
| `torobpay` | — | ✓ Only all of it | ✓ | ✓ Settle, update, eligibility |
| `snapppay` | ✓ Before settle | ✓ Only all of it | ✓ | ✓ Settle, update, eligibility |
| `azki` | ✓ | ? | ✓ | ? |
| `tara` | ? | ? | ? | ? |
| `bajet` | ? | ? | ✓ | ? |
| `vibe` | ? | ? | ? | ? |
| `etebarino` | ? | ? | ? | ? |

The words under **More** mean:

- **settle** finishes a payment after verify. Without it, the money can go back to the customer.
- **deliver** tells the service that the customer has the goods.
- **update** lowers the amount after the purchase, for example when the customer returns one of the items.
- **eligibility** tells whether the customer can buy this amount in installments.
- **[inquiries](#inquiries)** tell whose a card, an IBAN, or a mobile number is.
- **[payouts](#payouts)** send money from your account to an IBAN.

A call that has no ✓ here fails with `unsupported`, and nothing is sent.

Some of them have conditions:

- **Pasargad** takes a payment back only until verify, which confirms it at once. After that it has a refund, which needs the customer's whole card number, and no payment has that.
- **Mellat** refunds only a payment that you settled, from the credit that your shop has there; without enough of it, the error is `insufficient_balance`. It may be off for your terminal, so ask Behpardakht for it. A payment can have several refunds, up to its amount. The id of a refund must not be the id of an order too. Mellat finds a refund only by the number of its answer: when that answer was lost the refund stays `unknown`, and a person must look in Mellat's panel before anyone sends it again. `RefundStatus` follows an older guide of the bank, from 2010.
- **Sadad and Parsian** have a refund, as a separate service with its own account. For Sadad, the two open packages that call it use different addresses and signatures, and for Parsian there is only one package. We don't guess with money, so these wait for their documentation.
- **IranKish** also finds a payment whose customer never came back. When its status is `pending`, the customer paid and you didn't verify: call verify with the payment that the status returned, without a callback. A payment that nobody paid is an error, such as `in_progress`.
- **IranKish and Sepehr** reverse only for a terminal that may do it. Ask your bank for it. IranKish does it until 23:45 of the same day.
- **AsanPardakht** reverses until you settle, and settles by itself 3 hours after the payment.
- **Zarinpal** needs `ZARINPAL_ACCESS_TOKEN` and `ZARINPAL_TERMINAL_ID` for a refund, and its sandbox has none. It follows Zarinpal's own SDKs, because its documentation has no page about refunds now. It can't tell later where a refund is, so `RefundStatus` fails with `unsupported`. If a refund is `unknown`, look in Zarinpal's panel before you send it again.
- **Zibal** refunds from your company's bank account that is connected to it, and needs `ZIBAL_ACCESS_TOKEN` and `ZIBAL_ACCOUNT_ID`. A whole payment goes back at once when its bank still can.
- **Shepa** refunds from the balance of its refund service, which you ask it to turn on. It can't tell later where a refund is, so `RefundStatus` fails with `unsupported`.
- **IranDargah** has a refund, but its documentation gives only the address and not the fields.
- **PayPing** explains only the status of a paid payment, and the others come as `unknown_error` with its number. It reverses only a payment that started with `isReversible` in the order's `extra`.
- **Vandar** refunds only the payments that went through Saman or Behpardakht.
- **Aqaye Pardakht** needs `AQAYEPARDAKHT_ACCOUNT` and `AQAYEPARDAKHT_CODE` for the status. It tells only that the customer paid, and not whether you verified, so the payment stays `pending` until you verify it. A payment that isn't paid is the error `in_progress`.

### Banks

| Name | Amounts (toman) | Verify within |
| --- | --- | --- |
| `saman` | | 30 minutes |
| `mellat` | | |
| `parsian` | | |
| `sadad` | | |
| `pasargad` | | 10 minutes |
| `irankish` | | |
| `asanpardakht` | | 30 minutes |
| `sepehr` | | |

An empty cell means that we know no limit. An amount outside the limits fails with `amount_out_of_range` before anything is sent.

Copy the lines of your gateway to `.env`:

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

Saman needs three things to know:

- Give Saman the IP of your server, or no payment starts.
- The customer goes there with a form that the browser posts, so use the package's redirect, or [send the form yourself](#send-the-customer-from-an-spa). The payment page opens only when the browser tells which site it came from, so don't send `Referrer-Policy: no-referrer`.
- Saman knows a payment by the receipt in the callback. When the customer never comes back there is no receipt, so verify fails with `in_progress`, and Saman gives the money back after 30 minutes. The package refuses a receipt that came for another payment in the last day. It keeps this in the cache, so use one that all your servers share.

A terminal that has BluPay needs no setting: the payment goes to the address that Saman answers.

Most of the other banks also need the IP of your server, and these are good to know:

- **Mellat and AsanPardakht** give `verified` after verify, and give the money back when nobody settles. Call settle every time, as in the example.
- **Bank order numbers.** Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, and Etebarino take only numbers. The package sends your id when it is a number of up to 15 digits, and otherwise makes 15 digits from it, always the same ones. `pardakht.Number(id)` in Go tells them.
- **IranKish** gives a public key. Put the PEM on one line in `.env`, in quotes and with `\n` for the ends of its lines.
- **Sepehr** listens on port 8081, so your server's firewall must let it out.

### Facilitators

| Name | Amounts (toman) | Verify within |
| --- | --- | --- |
| `zarinpal` | to 100,000,000 | |
| `zibal` | 100 to 400,000,000 | |
| `jibit` | 500 to 200,000,000 | |
| `vandar` | from 100 | 20 minutes |
| `payping` | | 10 minutes |
| `nextpay` | | 10 minutes |
| `aqayepardakht` | 1,000 to 400,000,000 | |
| `novinopay` | 2,000 to 400,000,000 | 10 minutes |
| `sepal` | from 10,000 | |
| `paystar` | 10,000 to 50,000,000 | 10 minutes |
| `bitpay` | from 100 | |
| `shepa` | | 15 minutes |
| `parspal` | | |
| `irandargah` | 10,000 to 400,000,000 | |
| `payfa` | | |
| `sepordeh` | | |

Copy the lines of your gateway to `.env`:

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

**Vandar's refresh token** is what refunds, inquiries, and payouts work with, and it needs care:

- Take the first one from Vandar's panel. Vandar replaces it at each use, so after the first time the newest one is only in the cache. Use a cache that keeps its data and that all your servers share, such as Redis.
- It ends after 10 days without a use. Ask for the [balance](#payouts) once a day from the scheduler, and it never does.
- If the cache is lost, put a new token from the panel in `.env`.

A refund at Vandar leaves your wallet, and its answer can't be asked again when it is lost. The refund is then `unknown`, and a person must look in Vandar's panel before anyone sends it again.

### Credit services

| Name | Amounts (toman) | Verify within |
| --- | --- | --- |
| `digipay` | | 3 minutes |
| `torobpay` | 20,000 to 100,000,000 | 10 minutes |
| `snapppay` | | |
| `azki` | | |
| `tara` | | |
| `bajet` | | |
| `vibe` | | |
| `etebarino` | | |

Copy the lines of your gateway to `.env`:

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

What each of them wants to know about the order is in [Buy now, pay later](#buy-now-pay-later).

### Where each gateway comes from

| | |
| --- | --- |
| Its own documentation | Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, PayStar, Shepa, ParsPal, IranDargah, Sepordeh, Pasargad, IranKish, AsanPardakht, Digipay, TorobPay, and Mellat |
| The code of other open packages that work with it | Parsian, Sadad, Sepehr, BitPay, Payfa, SnappPay, Azki Vam, Tara, Bajet, Vibe, and Etebarino |

Mellat follows the guide of Behpardakht itself, version 1.29 from 2023, which another open project keeps. The status of a payment at IranKish follows three open packages, which agree. We found no full documentation of the second group: most of them give it only to their merchants. A code that they don't have comes as `unknown_error`. If you have the documentation or find a difference, please [open an issue](https://github.com/spirket/laravel-pardakht/issues).

IDPay and Pay.ir are left out, because the other packages removed them.

## Several gateways at once

All the gateways that you set up are active together, and the order picks one. For a second account of the same gateway, give it another name. Its variables start with that name:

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

An order without a gateway goes to `PARDAKHT_GATEWAY`, or to the first one in the list that takes the amount. With `fallback`, the next gateway is tried when a payment can't start:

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

Fallback is only for the start, when no money has moved. The payment's `gateway` tells which one took it, and a payment that has started never moves to another.

### Accounts from your own database

Give the package a function that returns your accounts, and an admin can change them without a new `.env` and without a restart:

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

The function is called once in each operation, and its answer is never kept. A change works at once, also under Octane and in queue workers. In Go, `drivers.All()` comes from `github.com/spirket/laravel-pardakht/drivers` and has all gateways.

- **`settings`** has the names of the gateway's variables without the first part, in small letters: `merchant_id` for `ZARINPAL_MERCHANT_ID`. In PHP they are the names in `config/pardakht.php`. A setting that is missing never comes from `.env`. These are secrets, so encrypt the column.
- **The order picks** an account by its `name`. With the name of a driver, such as `zarinpal`, or without a gateway, it goes to the first active account by `priority` that takes the amount. `PARDAKHT_GATEWAY` has no part in it.
- **`limit`** is the most that one payment may have. A larger one goes to the next account.
- **An account that is not `active`** takes no new payment, but its old ones can still be verified and refunded. So turn an account off and never delete it, and never give its name to another one.
- **An account with a wrong setting** is left out, with an error in the log, and the others work on.
- **Without any account,** the gateways of `.env` or of your code are used. Payments that started with them can be verified later too.
- When the function fails, nothing is sent. A start fails, and a verify is `unknown`, so your job tries it again.

## Checkout page

`Available` returns the gateways that take an amount, for the customer to choose from. It leaves out those with other limits, asks TorobPay and SnappPay whether they take the amount, and doesn't wait more than 5 seconds for an answer:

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

`Gateways`, `gateways`, and `Pardakht::gateways()` return all of them without asking anyone. Of several [accounts](#accounts-from-your-own-database) at one gateway, `Available` returns only the first that takes the amount.

## Who must pay

A wallet, an exchange, or a lender must know that the money came from the customer's own account. Give the order a `payer`, and fill in what you know of them: the national code, the mobile number, or the cards that may pay:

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

Each gateway gets this in its own fields. The buyer's `customer` is something else: gateways only fill their page with it.

### What each gateway enforces

| Gateway | National code | Mobile | Cards | Card's hash |
| --- | --- | --- | --- | --- |
| `zibal` | ✓ | ✓ | ✓ Any number | — |
| `vandar` | ✓ With mobile | — | ✓ Up to 10 | ✓ |
| `jibit` | With a setting | — | With a setting | Only a yes |
| `pasargad` | With a setting | With a setting | ✓ Only one | ✓ |
| `irankish` | With a setting | — | — | — |
| `zarinpal` | — | — | ✓ Only one | ✓ |
| `nextpay` | — | — | ✓ Only one | — |
| `aqayepardakht` | — | — | ✓ Only one | — |
| `novinopay` | — | — | ✓ Only one | — |
| `payping` | — | — | — | Only a yes |
| `saman` | — | — | — | Only a yes |

The gateways that aren't here have none of this. A gateway that takes only one card isn't told when you allow more, and then verify compares the card itself.

**The card's hash** is the SHA-256 of its number, with which verify compares the allowed cards. **Only a yes** means that an allowed card is certain when the hash is the same, but another hash proves nothing, because the gateway doesn't explain how it makes it.

**With mobile** means that Vandar checks the national code only when the mobile number is there too.

**With a setting** means that the gateway checks it only after it turned that on for your account. Ask for it first, and then write it in `JIBIT_PAYER_CHECKS`, `PASARGAD_PAYER_CHECKS`, or `IRANKISH_PAYER_CHECKS`, such as `national_code,cards`. Without the setting, the package doesn't say that the gateway enforces it.

Ask before you show the gateways, and leave out those that can't make sure of your payer:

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

### What verify tells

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
| `yes` | The gateway made sure of the payer, or the hash of the card is one of the allowed ones |
| `no` | Another card paid |
| `unknown` | The gateway enforces nothing of it, and the hidden card doesn't speak against it |

- **A payment with `no` is still paid.** The money is with you. Don't deliver, and give it back with `reverse` or `refund`.
- **`yes` is about what is in `payer.enforced`.** With `card` or `cards` there, only the card was compared, and not the national code.
- A gateway that finds another person's card before it takes the money fails with `payer_mismatch`, and the payment is `failed`.
- The payment never keeps the national code or a whole card. It has the SHA-256 of the allowed cards with their first and last digits, and from these two someone can find the number. So keep the payment's column private, and never send the whole payment to a browser.

## Buy now, pay later

A credit service is a gateway like the others, and only asks for more about the order. The total of the items, tax, and shipping, less the discount, must be the amount. The package checks it before anything is sent.

### The order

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

### What each service needs

- **TorobPay** needs the items and everything about the customer except the email.
- **SnappPay** needs the items and the mobile number. The order's id must have 5 to 10 digits, or a letter in it.
- **Azki Vam** and **Tara** need the items and the mobile number. Tara also asks for the customer's IP, which goes in the order's `extra` as `ip`.
- **Vibe** and **Etebarino** need the items. In Etebarino, an item's `category` is the product group that it gave your shop.
- **Bajet** can take the customer's `nationalId` and the `basketItems` in `extra`.
- **Digipay** needs only the mobile number, and the items for buy now, pay later. An item can have a `kind`, which Digipay uses: durable, consumable, service, or semi-durable.

### After the payment

- **TorobPay and SnappPay** give `verified` after verify, and settle makes it `paid`. TorobPay settles by itself after 10 minutes.
- **SnappPay** has reverse before settle, and refund after it. To give back a part, send the items that are left with update.
- **Digipay** needs deliver when the customer gets the goods, for credit purchases. A purchase that isn't verified within 3 minutes goes back to the customer.

## Refunds and other actions

Give each refund your own id, and save it like a payment:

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

A refund usually stays `refund_pending` for some time. When its answer is lost, ask for its status first. After `refund_not_found` it never arrived, and it is safe to send it again.

The other actions, for the [gateways that have them](#gateways):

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

| | |
| --- | --- |
| Reverse | Undoes a whole payment before the bank settles it |
| Deliver | Tells the credit service that the customer has the goods |
| Update | Lowers a credit payment to the items that are left after a return |
| Status | Asks where a payment stands and changes nothing. A payment that isn't verified yet is `pending` here, even when the customer paid |

## Inquiries

Vandar, Jibit, and NextPay can tell whose a card or an IBAN is, and whether what a person gave you belongs to them. Vandar and Jibit also know foreigners and companies. All of them take a fee for each inquiry, so keep the answer.

### Turn it on

```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```

These are apart from the payment settings, and you can have only one of them. A company without settings for payments isn't on the checkout page and is never the default gateway. Read about [Vandar's refresh token](#facilitators) before you use it.

### Ask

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

Dates are in the Iranian calendar. Spaces, dashes, and slashes in cards, IBANs, and dates are fine.

- **Photos** are data URLs, which an `<img>` shows as they are. A photo that the registry doesn't have is empty, and without any the error is `not_found`.
- **Signers** have the registry's text about whose signatures bind the company, and the board. A member's time can be over, so look at the end date.
- The dates in the answers about foreigners and companies are as the company writes them. Vandar's dates of a foreigner and of the board are in the Gregorian calendar.

### What each one has

| | Vandar | Jibit | NextPay |
| --- | --- | --- | --- |
| The account of a card | Yes, with two fees | Yes | Yes, the IBAN and the name |
| The account of an IBAN | Yes | Yes | No |
| National code and mobile number (Shahkar) | Yes | Yes | Yes |
| National code and IBAN | Yes | Yes, also with a birth date | No |
| National code and card | No | Yes, also with a birth date | No |
| Mobile number and card | Yes | No | No |
| Name and a card or an IBAN | No | Yes | No |
| National code, birth date, and name | Yes | Yes | No |
| Who has a national code and a birth date | Yes | Yes | Yes |
| The address of a postal code | Yes | Yes | No |
| The photos of the national card and the birth certificate | Yes | No | No |
| Who has a FIDA code (foreigners) | Yes | Yes | No |
| The company of a national ID | Yes | Yes | No |
| Who signs for a company, and its board | Yes, without their national codes | Yes, with two more fees | No |
| A company and a mobile number or an IBAN | No | Yes | No |

NextPay documents the whole answer only for who has a national code. The fields of the card and of Shahkar come from another open package. NextPay has an inquiry for an IBAN too, but we don't know the fields of its answer.

A pair that the company doesn't have fails with `unsupported`. Names match from a similarity of 80 percent, and `similarity` has the number, so you can decide for yourself.

### When it finds nothing

A number that the company doesn't know is the error `not_found`. Two things that don't belong together are no error: `matched` is false. An empty account at the company is `insufficient_balance`. The error of an inquiry has no status, because no payment has a part in it.

What you asked and what came back tell who a person is, so neither is ever in the log. There is no event either.

## Payouts

A payout sends money from your account at Vandar, Jibit, or NextPay to any IBAN, for example to a seller. Aqaye Pardakht sends it only to the IBANs that you registered in its panel.

### Turn it on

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

Read about [Vandar's refresh token](#facilitators) before you use it. Jibit may ask for the IP of your server for larger amounts. Without `JIBIT_PAYOUT_IBAN` the balance is `unsupported`. Aqaye Pardakht needs `AQAYEPARDAKHT_PIN` too.

### Send money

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

Each company wants something of its own:

- **Vandar** requires the `reason`, one of the central bank's codes, such as `GDDS`, and the amount must be whole tomans.
- **Jibit** takes one of its own names as the `reason`, and it can be empty.
- **NextPay** requires the name of the account's owner, as `name` in the payout's `extra`. The id can have only English letters, digits, `-`, and `_`. The fee leaves your balance, so the whole amount arrives.
- **Aqaye Pardakht** takes whole tomans, from 5,000.

### Ask where it is

Banks move the money in cycles, so a payout stays `pending` for a while. Ask from a job:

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

| | |
| --- | --- |
| `pending` | On its way |
| `paid` | It arrived. A bank can still send it back, for example from a closed account, and then it becomes `failed` |
| `canceled` | You took it back |
| `failed` | It didn't leave, or it came back |
| `unknown` | The answer was lost, or only a part arrived |

Two of them tell less:

- **NextPay** explains only the status of a payout that arrived. Until then the status call is the error `unknown_result`, with NextPay's own word in `bank_code`, and the payout keeps the status that it had. Look in NextPay's panel when it stays so for more than a day or two.
- **Aqaye Pardakht** doesn't take your id. When the answer of a payout is lost, nobody can ask for it, and a person must look in its panel before anyone sends it again.

### When the answer is lost

After `unknown`, never send the money again first. Wait some minutes and ask for the status. When that says `failed` or `canceled`, send a payout with a new id. When it stays `unknown`, a person must look in the company's panel.

A payout with a `tracking_code`, or one that isn't `pending`, is never sent twice: it fails with `invalid_state`. Payouts aren't in the package's tables, so save them yourself. Each operation of a payout dispatches its own event: `PayoutEvent` in Go, and `PayoutFinished` in Rust and PHP.

## Statuses

| | | What to do |
| --- | --- | --- |
| `pending` | The customer hasn't come back | Wait, or verify from a job |
| `verified` | The money is certain, and settle is left | Settle |
| `paid` | Done | Deliver the order |
| `canceled` | The customer left | Offer another try |
| `failed` | Not paid | Offer another try |
| `unknown` | The answer was lost | Say neither yes nor no, and [verify again](#lost-answers) |
| `reversed` | Undone | |
| `refund_pending` | The gateway took the refund | Ask for its status later |
| `refunded` | The money went back | |

`payment.Paid()`, `payment.paid()`, and `$payment->paid()` are true for `verified` and `paid`.

## Errors

Every action fails in one way:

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

| Code | |
| --- | --- |
| `invalid_ip`, `invalid_merchant`, `invalid_merchant_or_ip`, `invalid_credentials`, `merchant_inactive`, `not_allowed`, `invalid_callback_url` | **Your account or settings.** Someone has to fix them |
| `invalid_request`, `amount_out_of_range`, `duplicate_order`, `too_many_requests`, `unsupported` | **The request.** Nothing was charged |
| `canceled`, `not_paid`, `payer_mismatch`, `customer_not_eligible` | **The customer** didn't pay, paid with a card that isn't the [payer's](#who-must-pay), or the credit service refused them |
| `payment_not_found`, `callback_mismatch`, `amount_mismatch`, `verify_expired`, `invalid_state`, `in_progress` | **The payment** can't do this, or can't do it now. After `verify_expired` the money goes back to the customer |
| `refund_not_allowed`, `refund_expired`, `refund_exceeds_payment`, `refund_not_found`, `refund_failed` | **The refund** |
| `not_found`, `insufficient_balance` | **An inquiry or a payout.** The company has nothing under this number, or your account there doesn't have the money |
| `gateway_error`, `gateway_unreachable`, `unknown_result`, `unknown_error` | **The gateway.** Nothing changed after `gateway_unreachable`. After the others it may have |

A code that we don't know is `unknown_error`, with the bank's code and message, and never a guess.

## Lost answers

When a verify has no answer, the money may have moved. The status is then `unknown`, not `failed`. Run a job every few minutes that verifies again the payments that are `pending` or `unknown`:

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

It is safe to repeat. Where a second verify is an error at the gateway, the package asks for the status first. Stop after an hour or so, and let a person look at what is still `unknown`. A payment whose customer never came back is `in_progress` until its time ends.

Without a callback, Saman, Mellat, IranKish, Sepehr, PayPing, PayStar, BitPay, ParsPal, Sepordeh, Digipay, and Etebarino can't verify, because only the callback has the number that they need. Save the payment that a failed verify returns, as in the example above, and the job can finish it. At IranKish, asking for the status brings that number too.

## Logs

Every callback, request, and operation is one line, with the fields apart:

```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```

- `unknown` is an error, a problem with your account or request is a warning, and a customer who didn't pay is only information.
- `PARDAKHT_LOG_BODIES=true` adds what is sent and received.
- Keys, tokens, passwords, addresses, and names are never in the log. Cards and mobile numbers keep only their first and last digits.
- In PHP, `PARDAKHT_LOG_CHANNEL` sends the lines to a channel of their own.

## Events

Each operation ends with one event, well or not. It has the operation, the payment, the refund, the error, and how long it took:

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

A listener that fails is in the log and doesn't fail the payment.

## Stored payments

With `PARDAKHT_STORE=true` the package keeps each payment in `pardakht_payments`, and each operation with its bank code in `pardakht_events`. In Rust, add the feature: `cargo add laravel-pardakht --features store`.

The package never makes a table by itself. Copy its migration into your application, where you can change it, and run `migrate`:

| | |
| --- | --- |
| **Go** | `laravel pardakht:publish migrations` |
| **Rust** | `laravel pardakht:publish migrations` |
| **PHP** | `php artisan vendor:publish --tag=pardakht-migrations` |

In Go, add the line that the command prints to `All` in `database/migrations/migrations.go`. In Rust, build the application again. A file that is already there stays as it is.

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

It is for support and reports, and it isn't required. The events tell what happened to a payment, in order.

## Development and tests

The `fake` gateway pays without a bank. The customer comes straight back, and the payment is paid, by the order's payer when it has one. It refuses to work in production.

| | |
| --- | --- |
| **Go** | `fake.New()`, from `github.com/spirket/laravel-pardakht/fake` |
| **Rust** | `gateways::Fake::default()` |
| **PHP** | `PARDAKHT_FAKE=true` |

To see how your application handles a failure, give it a code, and each verify fails with it:

| | |
| --- | --- |
| **Go** | `&fake.Gateway{Fails: pardakht.UnknownResult}` |
| **Rust** | `Fake { fails: Some(Code::UnknownResult), ..Default::default() }` |
| **PHP** | `config(['pardakht.gateways.fake.fails' => Code::UnknownResult])` |

The requests go through Laravel's own HTTP client, so its fakes work too.

## Your own gateway

A gateway needs `info`, `start`, and `verify`. It only talks to its bank. The locks, logs, events, and statuses come from the package.

### Write it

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

### Turn it on

Add it to the list in Go and Rust. In PHP, add an entry to `gateways` in `config/pardakht.php` with its class as `driver`. The gateway is active when the settings in `REQUIRED` have values.

For [accounts from your database](#accounts-from-your-own-database), add it to the map of `drivers.All()` in Go, and with `.driver("mybank", |name| MyBank { name, ..Default::default() })` in Rust, where `info` must return that name. In PHP, the account's `driver` is the class.

### Give it more

For a refund, reverse, status, inquiry, or payout, Go and PHP have an interface for each, and Rust has a method on the same trait. A bank that needs a posted form fills `redirect_fields`, and `redirect` makes the page. A gateway that checks the [payer](#who-must-pay) tells it in the `payer_checks` of its `info`.

## Settings

| Variable | Unless set | |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | The first one that takes the amount | The gateway of an order that names none |
| `PARDAKHT_TIMEOUT` | `30` | The seconds that one request may take |
| `PARDAKHT_LOG_BODIES` | `false` | Adds what is sent and received to the log |
| `PARDAKHT_STORE` | `false` | Keeps payments and events in [two tables](#stored-payments) |
| `PARDAKHT_FAKE` | `false` | PHP: turns on the `fake` gateway |
| `PARDAKHT_LOG_CHANNEL` | Laravel's | PHP: the log channel |
| `PARDAKHT_CACHE_STORE` | Laravel's | PHP: the cache store |

In PHP, get the config file with `php artisan vendor:publish --tag=pardakht-config`. The gateways of [your own database](#accounts-from-your-own-database) come before those of the settings.

## Before you go live

1. Pay a small amount with a real card, and look at the payment in the gateway's panel.
2. Cancel a payment, and open the callback of a paid one twice.
3. Register your server's IP address and your domain in the gateway's panel.
4. When you have several servers, use a cache that they share, such as Redis. The package keeps its locks and access tokens there.
5. Run the [job](#lost-answers) for the payments that are `pending` or `unknown`.
6. If a gateway answers something else than its documentation says, please [open an issue](https://github.com/spirket/laravel-pardakht/issues) with the line from the log.

## License

[MIT](LICENSE)
