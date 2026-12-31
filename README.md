# Laravel Pardakht — Iranian payment gateways and BNPL

[Packagist](https://packagist.org/packages/spirket/laravel-pardakht) · [Documentation](https://spirket.github.io/laravel-pardakht/) · [Releases](https://github.com/spirket/laravel-pardakht/releases)

![laravel-pardakht example](docs/images/overview.png)

Laravel Pardakht gives you one checkout API for 24 Iranian payment gateways and 8 buy now, pay later (BNPL) services. Every gateway takes the same order and returns the same payment, so your code doesn't change when you change the gateway. The package works with [Laravel for PHP](https://github.com/laravel/framework) 10 to 13, [Laravel Go](https://github.com/laravel/go-framework), and [Laravel Rust](https://github.com/laravel/rust-framework). [راهنمای فارسی](README.fa.md)

The gateways include Mellat, Saman, Sadad, Parsian, Pasargad, Zarinpal, Zibal, Jibit, and Vandar. The credit services include SnappPay, Digipay, TorobPay, Azki Vam, and Tara. See [all of them](#gateways).

- **One set of errors:** about 650 error codes of the gateways become 33 codes and 9 statuses. You still get the gateway's own code and message.
- **Several gateways:** use many gateways, or many accounts at one gateway, from `.env` or from your database, each with a priority and a limit.
- **Payer checks:** give the order a payer, and find out whether the money came from that person's card, at the gateways that can tell.
- **Safe callbacks:** the package handles repeated callbacks, a callback of another payment, a wrong amount, and a lost answer.
- **Clear amounts:** an amount is always `rial(...)` or `toman(...)`, so the two can't be mixed up.
- **Refunds, inquiries, and payouts:** return money, check who owns a card or an IBAN, and send money to an IBAN, where the gateway supports it.
- **Logs:** every request is in the log, without keys, tokens, or whole card numbers.

The package loads no migration, route, or view by itself. Keep the payment with your order, or publish the package's two tables.

## Contents

[Installation](#installation) · [Taking a payment](#taking-a-payment) · [Gateways](#gateways) · [Multiple gateways](#multiple-gateways) · [Checkout page](#checkout-page) · [Checking the payer](#checking-the-payer) · [Buy now, pay later](#buy-now-pay-later) · [Refunds and other actions](#refunds-and-other-actions) · [Inquiries](#inquiries) · [Payouts](#payouts) · [Payment statuses](#payment-statuses) · [Error handling](#error-handling) · [Lost answers](#lost-answers) · [Logging](#logging) · [Events](#events) · [Stored payments](#stored-payments) · [Testing](#testing) · [Custom gateways](#custom-gateways) · [Configuration](#configuration) · [Going to production](#going-to-production) · [Migrating from shetabit/payment](#migrating-from-shetabitpayment) · [Upgrading](#upgrading)

## Installation

Install the package in your application:

```sh go
go get github.com/spirket/laravel-pardakht
```

```sh rust
cargo add laravel-pardakht
```

```sh php
composer require spirket/laravel-pardakht
```

In Go and Rust, register the package with the gateways that your application uses. In PHP, Laravel discovers the package, and a gateway is active when its settings are in `.env`:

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

Then add the settings of each gateway to `.env`. The variables of every gateway are in [Gateways](#gateways):

```ini
ZARINPAL_MERCHANT_ID=your-merchant-id
ZARINPAL_SANDBOX=true

TOROBPAY_CLIENT_ID=...
TOROBPAY_CLIENT_SECRET=...
TOROBPAY_USERNAME=...
TOROBPAY_PASSWORD=...
```

If a gateway that you registered misses a setting, the application doesn't start in Go and Rust. In PHP, a gateway without settings is off, and a gateway with only some of its settings gives an error.

## Taking a payment

A payment takes two requests. The first one starts the payment and sends the customer to the gateway. The second one is the callback: the customer comes back, and you verify the payment.

### Preparing the order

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

### Starting a payment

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

### Verifying the payment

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

### Registering the routes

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

### Redirecting from an SPA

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

### Payment fields

As JSON, a payment has these fields:

| Field | Description |
| --- | --- |
| `id`, `gateway`, `amount` | Your ID, the gateway's name, and the amount in rials |
| `status` | One of the [statuses](#payment-statuses) |
| `token` | The gateway's ID of the payment |
| `tracking_code` | The number to show to the customer |
| `reference` | The bank's reference number, if the gateway returns it |
| `card` | The card number, with its middle digits hidden |
| `card_hash` | The SHA-256 of the card number, if the gateway returns it |
| `payer_matched` | `yes`, `no`, or `unknown`, if the order has a [payer](#checking-the-payer) |
| `payer` | The checks of the gateway, and the hashes that verify compares |
| `already_verified` | True if an earlier call verified the payment |
| `redirect_url`, `redirect_fields` | Where the customer pays |
| `meta` | Data that the gateway needs later |

Go and Rust use the same fields in their own naming style. In PHP, they are properties such as `$payment->trackingCode`.

### Saving payments and other results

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

Save the whole payment, because later actions such as a refund need all of it. To search by one field, such as the tracking code, copy it to its own column, or let the package [store the payments](#stored-payments).

## Gateways

### Supported features

Every gateway can start and verify a payment. This table shows what else you can do with each one:

| Gateway | Reverse | Refund | Status | More |
| --- | --- | --- | --- | --- |
| **Banks** | | | | |
| `saman` | ✓ Up to 50 minutes | — | — | — |
| `mellat` | ✓ Before settle, up to 3 hours | ✓ Full or partial, after settle | ✓ | ✓ Settle |
| `parsian` | ✓ | Not in the package | ? | ? |
| `sadad` | ? | Not in the package | ? | ? |
| `pasargad` | ✓ Before verify | Not in the package | ✓ | — |
| `irankish` | ✓ Same day only | — | ✓ | — |
| `asanpardakht` | ✓ Before settle | — | — | ✓ Settle |
| `sepehr` | ✓ | ? | ? | ? |
| **Facilitators** | | | | |
| `zarinpal` | ✓ Up to 30 minutes | ✓ Full or partial | ✓ | — |
| `zibal` | — | ✓ Full or partial | ✓ | — |
| `jibit` | ✓ Some accounts only | ✓ Full or partial | ✓ | ✓ Inquiries, payouts |
| `vandar` | — | ✓ Full or partial | ✓ | ✓ Inquiries, payouts |
| `payping` | ✓ Up to 30 minutes | — | ✓ | — |
| `nextpay` | ✓ Up to 20 minutes | — | — | ✓ Inquiries, payouts |
| `aqayepardakht` | — | — | ✓ | ✓ Payouts |
| `novinopay` | — | — | — | — |
| `sepal` | — | — | ✓ | — |
| `paystar` | — | — | ✓ | — |
| `bitpay` | ? | ? | ? | ? |
| `shepa` | — | ✓ Full or partial | — | — |
| `parspal` | — | — | ✓ | — |
| `irandargah` | — | Not in the package | ✓ | — |
| `payfa` | ? | ? | ? | ? |
| `sepordeh` | — | — | ✓ Up to 24 hours | — |
| **Buy now, pay later (BNPL)** | | | | |
| `digipay` | — | ✓ Full or partial | — | ✓ Deliver |
| `torobpay` | — | ✓ Full only | ✓ | ✓ Settle, update, eligibility |
| `snapppay` | ✓ Before settle | ✓ Full only | ✓ | ✓ Settle, update, eligibility |
| `azki` | ✓ | ? | ✓ | ? |
| `tara` | ? | ? | ? | ? |
| `bajet` | ? | ? | ✓ | ? |
| `vibe` | ? | ? | ? | ? |
| `etebarino` | ? | ? | ? | ? |

- **✓** means that the package supports it. The text beside it is the gateway's limit.
- **Not in the package** means that the gateway has this feature, but you must use its panel or its own API.
- **—** means that the gateway's documentation doesn't have this feature.
- **?** means that the gateway's full documentation isn't public, so ask the gateway.

The columns are these actions:

- **Reverse** cancels a whole payment soon after it, for example when the goods are out of stock.
- **Refund** returns all or a part of the money later, for example when the customer returns an item.
- **Status** asks whether a payment was paid, and changes nothing.
- **Settle** finishes a payment after you verify it. Without it, the money can go back to the customer.
- **Deliver** tells a credit service that the customer has the goods.
- **Update** lowers the amount of a credit purchase after a return.
- **Eligibility** asks whether the customer can buy this amount in installments.
- **[Inquiries](#inquiries)** check who owns a card, an IBAN, or a mobile number, and **[payouts](#payouts)** send money to an IBAN.

An action without ✓ fails with `unsupported`, and nothing is sent.

### Conditions of each gateway

- **Pasargad** can reverse a payment only before you verify it. After that it needs the customer's whole card number for a refund, which no payment has.
- **Mellat** refunds only a settled payment, from your shop's credit there. Without enough credit, you get `insufficient_balance`. Ask Behpardakht to turn refunds on for your terminal. A payment can have several refunds, up to its amount. The ID of a refund must be different from the ID of every order.
- **Sadad and Parsian** offer refunds as a separate service whose documentation isn't public, so the package doesn't call it.
- **IranKish** can find a payment whose customer never came back. If its status is `pending`, the customer paid and you must verify it: call verify with the payment that the status returned, without a callback. A payment that nobody paid gives an error, such as `in_progress`.
- **IranKish and Sepehr** reverse a payment only if your bank has allowed it for your terminal. IranKish does it until 23:45 of the same day.
- **AsanPardakht** can reverse a payment until you settle it. It settles by itself 3 hours after the payment.
- **Zarinpal** needs `ZARINPAL_ACCESS_TOKEN` and `ZARINPAL_TERMINAL_ID` for a refund, and has no refunds in its sandbox. It can't report the status of a refund, so `RefundStatus` fails with `unsupported`.
- **Zibal** refunds from the company bank account that is connected to it, and needs `ZIBAL_ACCESS_TOKEN` and `ZIBAL_ACCOUNT_ID`. If the bank still allows it, a whole payment is returned at once.
- **Shepa** refunds from the balance of its refund service, which you must ask it to turn on. It can't report the status of a refund, so `RefundStatus` fails with `unsupported`.
- **IranDargah** has refunds, but doesn't document the fields of the request.
- **PayPing** documents only the status of a paid payment. The others give `unknown_error` with its number. It reverses only a payment that you started with `isReversible` in the order's `extra`.
- **Vandar** refunds from your wallet there, and only the payments that went through Saman or Behpardakht.
- **Aqaye Pardakht** needs `AQAYEPARDAKHT_ACCOUNT` and `AQAYEPARDAKHT_CODE` for the status. It reports that the customer paid, but not whether you verified the payment, so the payment stays `pending` until you verify it. An unpaid payment gives `in_progress`.

> [!WARNING]
> Mellat, Zarinpal, and Vandar can't find a refund whose answer was lost, and the refund stays `unknown`. Check the gateway's panel before you send it again, or the customer may get the money twice.

### Banks

| Gateway | Amount (toman) | Verify within |
| --- | --- | --- |
| `saman` | | 30 minutes |
| `mellat` | | |
| `parsian` | | |
| `sadad` | | |
| `pasargad` | | 10 minutes |
| `irankish` | | |
| `asanpardakht` | | 30 minutes |
| `sepehr` | | |

An empty cell means that the gateway documents no limit. An amount outside the limits fails with `amount_out_of_range` before anything is sent.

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

**Saman** has these requirements:

- Register your server's IP address with Saman. Otherwise, no payment starts.
- The browser must post a form to Saman, so use the package's redirect or [submit the form yourself](#redirecting-from-an-spa). Saman checks which site the customer came from, so don't send the `Referrer-Policy: no-referrer` header.
- Saman identifies a payment by the receipt in the callback. If the customer never comes back, verify fails with `in_progress`, and Saman returns the money after 30 minutes.
- To refuse a receipt that was used for another payment, the package keeps each receipt in the cache for a day. Use a cache that all your servers share.
- A terminal with BluPay needs no other setting.

Most of the other banks also need your server's IP address. In addition:

- **Mellat and AsanPardakht** return `verified` after verify, and return the money to the customer if you don't settle. Call settle every time, as in the example.
- **Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, and Etebarino** accept only a number as the order ID. If your ID is a number of up to 15 digits, the package sends it as it is. Otherwise, it makes a 15-digit number from your ID, and the result is always the same. In Go, `pardakht.Number(id)` returns this number.
- **IranKish** gives you a public key. Write the PEM on one line in `.env`, in quotes, with `\n` at the end of each line.
- **Sepehr** uses port 8081, so your firewall must allow outgoing connections to it.

### Payment facilitators

| Gateway | Amount (toman) | Verify within |
| --- | --- | --- |
| `zarinpal` | Up to 100,000,000 | |
| `zibal` | 100 to 400,000,000 | |
| `jibit` | 500 to 200,000,000 | |
| `vandar` | From 100 | 20 minutes |
| `payping` | | 10 minutes |
| `nextpay` | | 10 minutes |
| `aqayepardakht` | 1,000 to 400,000,000 | |
| `novinopay` | 2,000 to 400,000,000 | 10 minutes |
| `sepal` | From 10,000 | |
| `paystar` | 10,000 to 50,000,000 | 10 minutes |
| `bitpay` | From 100 | |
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

**Vandar's refresh token** is needed for refunds, inquiries, and payouts:

- Copy the first token from Vandar's panel to `.env`. Vandar replaces the token each time it is used, and the package keeps the newest one in the cache. Use a persistent cache that all your servers share, such as Redis.
- The token expires after 10 days without use. To keep it, ask for the [balance](#checking-a-payout) once a day from the scheduler.
- If you lose the cache, copy a new token from the panel to `.env`.

### Credit services

| Service | Amount (toman) | Verify within |
| --- | --- | --- |
| `digipay` | | 3 minutes |
| `torobpay` | 20,000 to 100,000,000 | 10 minutes |
| `snapppay` | | |
| `azki` | | |
| `tara` | | |
| `bajet` | | |
| `vibe` | | |
| `etebarino` | | |

Copy the lines of your service to `.env`:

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

These services need more information about the order. See [Buy now, pay later](#buy-now-pay-later).

### Sources

Each gateway in this package follows one of these sources:

| Source | Gateways |
| --- | --- |
| The gateway's own documentation | Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, PayStar, Shepa, ParsPal, IranDargah, Sepordeh, Pasargad, IranKish, AsanPardakht, Digipay, TorobPay, and Mellat |
| The code of other open packages that work with it | Parsian, Sadad, Sepehr, BitPay, Payfa, SnappPay, Azki Vam, Tara, Bajet, Vibe, and Etebarino |

Mellat follows version 1.29 of Behpardakht's own guide, from 2023, and its `RefundStatus` follows an older guide from 2010. The payment status of IranKish and the refund of Zarinpal follow open packages and SDKs, because the public documentation doesn't have them.

The gateways in the second row give their full documentation only to merchants. If one of them returns a code that the package doesn't know, you get `unknown_error`. If you have the documentation or find a difference, please [open an issue](https://github.com/spirket/laravel-pardakht/issues).

IDPay and Pay.ir aren't supported.

## Multiple gateways

All the gateways that you configure are active together, and each order may choose one. For a second account at the same gateway, give it a name of its own. Its variables start with that name:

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

An order that names no gateway goes to `PARDAKHT_GATEWAY`, or to the first gateway that takes its amount. To try another gateway when a payment can't start, list it in `fallback`:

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

The package uses `fallback` only for the start, when no money has moved. The `gateway` field of the payment tells which gateway took it. A payment that has started never moves to another gateway.

### Accounts from your database

You may keep the accounts in your database, so that an admin can change them without a new release or a restart. Give the package a function that returns them:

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

The package calls this function once in each operation and never keeps the result. A change applies at once, even under Octane and in queue workers. In Go, `drivers.All()` comes from `github.com/spirket/laravel-pardakht/drivers` and has every gateway.

- **`settings`** has the gateway's variables in lowercase, without the prefix: `merchant_id` for `ZARINPAL_MERCHANT_ID`. In PHP, they are the names in `config/pardakht.php`. A missing setting isn't read from `.env`.
- **Choosing an account:** an order may name an account. An order that names a driver, such as `zarinpal`, or no gateway goes to the first active account by `priority` that takes the amount. `PARDAKHT_GATEWAY` isn't used.
- **`limit`** is the largest amount of one payment. A larger payment goes to the next account.
- **`active`:** an inactive account takes no new payments, but you can still verify and refund its old ones.
- **Errors:** an account with a wrong setting is skipped, with an error in the log. If the function fails, nothing is sent: a start fails, and a verify is `unknown`, so that your job tries it again.
- **No accounts:** if the function returns none, the package uses the gateways from `.env` or your code.

> [!WARNING]
> Encrypt the `settings` column, because it has your keys. To stop using an account, make it inactive. Don't delete it or give its name to another account, because its old payments need it.

If your application has several tenants and their accounts have the same names, give each tenant its own cache prefix. The package keeps locks, access tokens, and verified payments in the cache by the name of the account.

## Checkout page

To let the customer choose a gateway, call `Available` with the amount. It returns the gateways that can take this amount:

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

It leaves out the gateways whose limits don't fit, and asks TorobPay and SnappPay whether they accept the amount. It waits at most 5 seconds for their answers. If you have several [accounts](#accounts-from-your-database) at one gateway, it returns only the first one that takes the amount.

To list every gateway without a request, use `Gateways`, `gateways`, or `Pardakht::gateways()`.

## Checking the payer

A wallet, an exchange, or a lender must know that the money came from the customer's own account. To check this, give the order a `payer` with what you know about the customer: the national code, the mobile number, or the cards that may pay:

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

The `customer` of an order is different. A gateway uses it only to fill its page.

### Checks of each gateway

| Gateway | National code | Mobile | Cards | Card hash |
| --- | --- | --- | --- | --- |
| `zibal` | ✓ | ✓ | ✓ Any number of cards | — |
| `vandar` | ✓ With mobile | — | ✓ Up to 10 cards | ✓ |
| `jibit` | With a setting | — | With a setting | Only a yes |
| `pasargad` | With a setting | With a setting | ✓ One card | ✓ |
| `irankish` | With a setting | — | — | — |
| `zarinpal` | — | — | ✓ One card | ✓ |
| `nextpay` | — | — | ✓ One card | — |
| `aqayepardakht` | — | — | ✓ One card | — |
| `novinopay` | — | — | ✓ One card | — |
| `payping` | — | — | — | Only a yes |
| `saman` | — | — | — | Only a yes |

The gateways that aren't in this table check nothing. If a gateway takes only one card and you allow more, the package compares the card itself when you verify.

- **Card hash** is the SHA-256 of the card number, which the package compares with the allowed cards. **Only a yes** means that an equal hash proves the card, but a different hash proves nothing, because the gateway doesn't document how it makes the hash.
- **With mobile** means that Vandar checks the national code only if you also give the mobile number.
- **With a setting** means that the gateway checks this only after it turns the check on for your account. Ask the gateway first. Then set `JIBIT_PAYER_CHECKS`, `PASARGAD_PAYER_CHECKS`, or `IRANKISH_PAYER_CHECKS`, such as `national_code,cards`.

To show only the gateways that can check your payer, ask each one what it enforces:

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

### Reading the result

After you verify the payment, `payer_matched` has the result:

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

| `payer_matched` | Meaning |
| --- | --- |
| `yes` | The gateway checked the payer, or the hash of the card is one of the allowed ones |
| `no` | Another card paid |
| `unknown` | The gateway checks nothing of the payer, and the visible digits of the card don't rule them out |

> [!WARNING]
> A payment with `no` is still paid, and you have the money. Don't deliver the order. Return the money with `reverse` or `refund`.

- `yes` covers only what is in `payer.enforced`. If it has only `card` or `cards`, the national code wasn't checked.
- If a gateway detects another person's card before it takes the money, you get `payer_mismatch`, and the payment is `failed`.
- The payment never keeps the national code or a whole card number. It keeps the SHA-256 of the allowed cards with their first and last digits, from which the number can be calculated. Never send the whole payment to a browser.

## Buy now, pay later

A credit service works like any other gateway, but needs more information about the order.

### Creating the order

Give the order its items and the customer. The items, tax, and shipping, less the discount, must add up to the amount. The package checks this before it sends anything:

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

### Required fields

- **TorobPay** needs the items and every field of the customer except the email.
- **SnappPay** needs the items and the mobile number. The order ID must have 5 to 10 digits, or contain a letter.
- **Azki Vam** needs the items and the mobile number.
- **Tara** needs the items, the mobile number, and the customer's IP address, as `ip` in the order's `extra`.
- **Vibe** and **Etebarino** need the items. For Etebarino, the `category` of an item is the product group that it gave your shop.
- **Bajet** accepts the customer's `nationalId` and the `basketItems` in `extra`.
- **Digipay** needs the mobile number, and also the items for buy now, pay later. An item may have a `kind`: durable, semi-durable, consumable, or service.

### Finishing the purchase

- **TorobPay and SnappPay** return `verified` after verify, and settle makes the payment `paid`. TorobPay settles by itself after 10 minutes.
- **SnappPay** has reverse before you settle, and refund after it. To return a part of the money, call update with the items that are left.
- **Digipay** needs a deliver call when the customer gets the goods of a credit purchase. If you don't verify a purchase within 3 minutes, the money goes back to the customer.

## Refunds and other actions

### Refunding a payment

Give each refund an ID of your own, and save it before you send it, as you save a payment:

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
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Refund;

$refund = Pardakht::refund($payment, new Refund('r-1001', Money::toman(50_000)));
// Save $refund->toArray(). Later, for one that is RefundPending or Unknown:
$refund = Pardakht::refundStatus($payment, $refund);
```

A refund usually stays `refund_pending` for some time.

> [!WARNING]
> If the answer of a refund is lost, its status is `unknown`. Don't make a new refund with another ID for it, because the money may go back twice. Ask for the status of the first one.

- **The same ID:** a refund is sent only once. If two requests send the same ID, or a job runs again, the second one gets the answer of the first. If that answer was lost, it gets `unknown_result`, and nothing is sent.
- **Sending again:** the same ID may go again after the gateway surely refused it, or after its status is `failed` or `refund_not_found`. The same ID with another amount is `duplicate_order`.
- **Several refunds of one payment:** the package compares each refund with the amount of the payment, but not the sum of them. Keep the sum yourself, and add up the refunds in a transaction that locks the order.

The package remembers a refund for 30 days in the cache, and also in the [stored events](#stored-payments), if you turn them on.

### Other actions

The [gateways that support them](#supported-features) also have these actions:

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

| Action | What it does |
| --- | --- |
| Reverse | Cancels a whole payment before the bank settles it |
| Deliver | Tells the credit service that the customer has the goods |
| Update | Lowers a credit payment to the items that are left after a return |
| Status | Asks about a payment and changes nothing. A payment that you haven't verified is `pending` here, even if the customer paid |

## Inquiries

Vandar, Jibit, and NextPay can tell you who owns a card or an IBAN, and whether two pieces of information belong to the same person. Vandar and Jibit also cover foreigners and companies. Each inquiry has a fee, so save the answer.

### Configuring inquiries

```ini
VANDAR_BUSINESS=your-business-name
VANDAR_REFRESH_TOKEN=...

JIBIT_INQUIRY_API_KEY=...
JIBIT_INQUIRY_SECRET_KEY=...

NEXTPAY_INQUIRY_API=...
```

These settings are separate from the settings for payments, and you may have only one of the two. A company that you use only for inquiries isn't on the checkout page and is never the default gateway. Before you use Vandar, read about its [refresh token](#payment-facilitators).

### Making an inquiry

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

Dates are in the Jalali calendar. You may write cards, IBANs, and dates with spaces, dashes, or slashes.

- **Photos** are data URLs that you can use in an `<img>`. A photo that the registry doesn't have is empty. If there are none, you get `not_found`.
- **Signers** have the registry's text about whose signatures bind the company, and the members of the board. A membership may have expired, so check its end date.
- **Dates of foreigners and companies** are in the format of the provider. Vandar's dates of foreigners and board members are Gregorian.

### Supported inquiries

| Inquiry | Vandar | Jibit | NextPay |
| --- | --- | --- | --- |
| The account of a card | Yes, with two fees | Yes | Yes, the IBAN and the name |
| The account of an IBAN | Yes | Yes | No |
| National code and mobile number (Shahkar) | Yes | Yes | Yes |
| National code and IBAN | Yes | Yes, also with a birth date | No |
| National code and card | No | Yes, also with a birth date | No |
| Mobile number and card | Yes | No | No |
| Name and a card or an IBAN | No | Yes | No |
| National code, birth date, and name | Yes | Yes | No |
| The person of a national code and a birth date | Yes | Yes | Yes |
| The address of a postal code | Yes | Yes | No |
| The photos of the national card and the birth certificate | Yes | No | No |
| The person of a FIDA code (foreigners) | Yes | Yes | No |
| The company of a national ID (11 digits) | Yes | Yes | No |
| The signers and the board of a company | Yes, without their national codes | Yes, with two more fees | No |
| A company and a mobile number or an IBAN | No | Yes | No |

NextPay fully documents only the answer about the owner of a national code. The fields of its card and Shahkar answers come from an open package. It also has an IBAN inquiry whose answer isn't documented, so the package doesn't support it.

An inquiry that the provider doesn't have fails with `unsupported`. Names match from a similarity of 80 percent, and you may read the number in `similarity`.

### Handling the result

- A number that the provider doesn't know gives the error `not_found`.
- Two values that don't belong together aren't an error: `matched` is false.
- If your account at the provider is empty, you get `insufficient_balance`.

The error of an inquiry has no payment status. The questions and the answers identify a person, so they are never in the log and dispatch no event.

## Payouts

A payout sends money from your account at Vandar, Jibit, or NextPay to any IBAN, for example to a seller. Aqaye Pardakht sends money only to the IBANs that you registered in its panel.

### Configuring payouts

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

- **Vandar:** first read about its [refresh token](#payment-facilitators).
- **Jibit** may need your server's IP address for larger amounts. Without `JIBIT_PAYOUT_IBAN`, the balance is `unsupported`.
- **Aqaye Pardakht** also needs `AQAYEPARDAKHT_PIN`.

### Sending a payout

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
use Illuminate\Support\Str;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;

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

Each provider has its own rules:

- **Vandar** requires a `reason`, which is one of the central bank's codes, such as `GDDS`. The amount must be in whole tomans.
- **Jibit** accepts one of its own names as the `reason`. It may be empty.
- **NextPay** requires the name of the account's owner, as `name` in the payout's `extra`. The ID may have only English letters, digits, `-`, and `_`. The fee is taken from your balance, so the whole amount arrives.
- **Aqaye Pardakht** accepts whole tomans, from 5,000.

### Checking a payout

Banks move the money in cycles, so a payout stays `pending` for some time. Check it from a job:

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

| Status | Meaning |
| --- | --- |
| `pending` | The money is on its way |
| `paid` | The money arrived. The bank can still send it back, for example from a closed account, and the payout then becomes `failed` |
| `canceled` | You canceled the payout |
| `failed` | The money wasn't sent, or it came back |
| `unknown` | The answer was lost, or only a part of it arrived |

- **NextPay** documents only the status of a payout that arrived. Before that, you get `unknown_result` with its own word in `bank_code`, and the payout keeps its status. If this lasts more than a day or two, check its panel.
- **Aqaye Pardakht** doesn't store your ID, so it can't find a payout whose answer was lost.

### Handling a lost answer

> [!WARNING]
> After `unknown`, don't send the money again. Wait some minutes and check the status first.

If the status is `failed` or `canceled`, send a payout with a new ID. If it stays `unknown`, or if the provider is Aqaye Pardakht, check the provider's panel.

The package never sends the same payout twice. If a payout has a `tracking_code`, or isn't `pending`, you get `invalid_state`. If two requests send the same ID, the second one gets the answer of the first, or `unknown_result` if that was lost. This is remembered for 30 days in the cache, so save the payout with its ID before you send it, and use that ID when a job runs again. The package doesn't store payouts in its tables, so save them yourself. Each operation dispatches an event: `PayoutEvent` in Go, and `PayoutFinished` in Rust and PHP.

## Payment statuses

A payment has one of these statuses:

| Status | Meaning | What to do |
| --- | --- | --- |
| `pending` | The customer hasn't come back yet | Wait, or verify from a job |
| `verified` | The payment is verified, but not settled | Settle it |
| `paid` | The payment is complete | Deliver the order |
| `canceled` | The customer canceled | Offer another try |
| `failed` | The customer didn't pay | Offer another try |
| `unknown` | The gateway's answer was lost | Tell the customer that you are checking, and [verify again](#lost-answers) |
| `reversed` | The payment was reversed | Nothing |
| `refund_pending` | The gateway accepted the refund | Ask for the refund's status later |
| `refunded` | The money went back to the customer | Nothing |

To check whether the money arrived, call `payment.Paid()`, `payment.paid()`, or `$payment->paid()`. It is true for `verified` and `paid`.

## Error handling

Every action gives the same type of error, with a code of the package and the gateway's own code:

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
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\PaymentException;

try {
    $payment = Pardakht::verify($payment, $request);
} catch (PaymentException $e) {
    $e->reason;      // Code::InvalidIp
    $e->status;      // where the payment stands now; $e->payment has all of it
    $e->bankCode;    // "-62", the gateway's own code
    $e->bankMessage; // the gateway's own words
}
```

### Error codes

| Codes | Cause |
| --- | --- |
| `invalid_ip`, `invalid_merchant`, `invalid_merchant_or_ip`, `invalid_credentials`, `merchant_inactive`, `not_allowed`, `invalid_callback_url` | **Your account or settings.** A person must fix them |
| `invalid_request`, `amount_out_of_range`, `duplicate_order`, `too_many_requests`, `unsupported` | **The request.** No money was taken |
| `canceled`, `not_paid`, `payer_mismatch`, `customer_not_eligible` | **The customer.** They didn't pay, paid with a card that isn't the [payer's](#checking-the-payer), or the credit service refused them |
| `payment_not_found`, `callback_mismatch`, `amount_mismatch`, `verify_expired`, `invalid_state`, `in_progress` | **The payment.** It isn't in a state that allows this action. After `verify_expired` the money goes back to the customer |
| `refund_not_allowed`, `refund_expired`, `refund_exceeds_payment`, `refund_not_found`, `refund_failed` | **The refund.** The gateway refused it or can't find it |
| `not_found`, `insufficient_balance` | **An inquiry or a payout.** The provider has no record of this number, or your account there is short of money |
| `gateway_error`, `gateway_unreachable`, `unknown_result`, `unknown_error` | **The gateway.** After `gateway_unreachable` nothing has changed. After the others, the payment may have changed |

If the package doesn't know a code, you get `unknown_error` with the gateway's own code and message.

## Lost answers

If verify gets no answer, the money may have moved. The status is then `unknown` and not `failed`. Run a job every few minutes that verifies the `pending` and `unknown` payments again:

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

You may repeat this safely. Where a second verify is an error at the gateway, the package asks for the status first. Stop after about an hour, and let a person check the payments that are still `unknown`. If the package stores the payments, [its table can find them](#finding-open-payments). A payment whose customer never came back gives `in_progress` until its time ends.

Some gateways can't verify a payment without the callback, because only the callback has the number that they need: Saman, Mellat, IranKish, Sepehr, PayPing, PayStar, BitPay, ParsPal, Sepordeh, Digipay, and Etebarino. For these gateways, save the payment that a failed verify returns, as in [Verifying the payment](#verifying-the-payment). The job can then finish it. At IranKish, the status also returns this number.

## Logging

Every callback, request, and operation is one line in the log, with separate fields:

```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```

- An `unknown` result is logged as an error, a problem with your account or your request as a warning, and a customer who didn't pay as information.
- To add the content of requests and answers, set `PARDAKHT_LOG_BODIES=true`.
- Keys, tokens, passwords, addresses, and names are never in the log. Cards and mobile numbers keep only their first and last digits.
- In PHP, you may send these lines to a separate channel with `PARDAKHT_LOG_CHANNEL`.

## Events

Each operation dispatches one event when it finishes, whether it succeeds or fails. The event has the operation, the payment, the refund, the error, and the duration:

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

If a listener fails, its error is in the log, and the payment isn't affected.

## Stored payments

The package can keep each payment in the `pardakht_payments` table, and each operation with its bank code in `pardakht_events`. Use them for support and reports. The payment in your order is still the one that your code works with.

### Creating the tables

Copy the migrations into your application, where you may change them, and run `migrate`:

```sh go
laravel pardakht:publish migrations
```

```sh rust
laravel pardakht:publish migrations
```

```sh php
php artisan vendor:publish --tag=pardakht-migrations
```

In Go, add the lines that the command prints to `All` in `database/migrations/migrations.go`. In Rust, build the application again. A file that already exists isn't changed, so run the command again after an upgrade to get the new ones.

In Go, the `DATABASE_URL` of a MariaDB server begins with `mariadb://`, and not with `mysql://`.

Then set `PARDAKHT_STORE=true`. In Rust, also turn on the feature:

```sh
cargo add laravel-pardakht --features store
```

### Reading a payment's history

You may read a stored payment, and its events in order:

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

### Finding open payments

The [job for lost answers](#lost-answers) can find its payments in the table. The table has an index for this query, so it stays fast with millions of payments:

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

Then verify each payment, as in [Lost answers](#lost-answers). Use the payment of your order, or the one that `find` returns if the order doesn't have it.

### Deleting old events

The package never deletes a row. If you don't need the old events, delete them once a day:

```go
_, err := db.Table("pardakht_events").WhereLt("created_at", time.Now().AddDate(-1, 0, 0)).Delete(ctx)
```

```rust
db::table("pardakht_events").filter(col("created_at").lt(laravel::now() - 1.year())).delete().await?;
```

```php
DB::table('pardakht_events')->where('created_at', '<', now()->subYear())->delete();
```

Keep the events at least as long as you may refund a payment. If the table is already large, delete one month at a time at first.

## Testing

The `fake` gateway takes a payment without a bank. The customer comes back at once and the payment is paid, by the order's payer if it has one. It doesn't work in production.

### Using the fake gateway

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

### Simulating a failure

To test how your application handles a failure, give the fake gateway an error code. Each verify then fails with that code:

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

The package sends its requests through Laravel's HTTP client, so you may also use the client's own fakes.

## Custom gateways

If the package doesn't have your gateway, you may add it. The package gives it the same locks, logs, events, and statuses.

### Writing the gateway

A gateway has three methods. `info` describes it, `start` begins a payment, and `verify` confirms it:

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

### Registering the gateway

In Go and Rust, add the gateway to the list in your application. In PHP, add an entry to `gateways` in `config/pardakht.php`, with your class as its `driver`. The gateway is active when the settings in `REQUIRED` have values.

For [accounts from your database](#accounts-from-your-database):

- In Go, add it to the map of `drivers.All()`.
- In Rust, call `.driver("mybank", |name| MyBank { name, ..Default::default() })`. Its `info` must return that name.
- In PHP, use your class as the account's `driver`.

### Supporting more actions

For refunds, reversals, statuses, inquiries, and payouts, implement the matching interface in Go and PHP, or the matching method of the trait in Rust. If your bank needs a posted form, fill `redirect_fields`, and `redirect` builds the page. If your gateway checks the [payer](#checking-the-payer), list the checks in the `payer_checks` of its `info`.

## Configuration

Set these variables in `.env`. The variables of each gateway are in [Gateways](#gateways):

| Variable | Default | Description |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | The first gateway that takes the amount | The gateway for an order that names none |
| `PARDAKHT_TIMEOUT` | `30` | The most seconds for one request |
| `PARDAKHT_LOG_BODIES` | `false` | Adds the content of requests and answers to the log |
| `PARDAKHT_STORE` | `false` | Stores payments and events in [two tables](#stored-payments) |
| `PARDAKHT_FAKE` | `false` | PHP only. Turns on the `fake` gateway |
| `PARDAKHT_LOG_CHANNEL` | Laravel's | PHP only. The log channel |
| `PARDAKHT_CACHE_STORE` | Laravel's | PHP only. The cache store |

In PHP, you may publish the configuration file:

```sh
php artisan vendor:publish --tag=pardakht-config
```

[Accounts from your database](#accounts-from-your-database) take priority over the gateways in the settings.

## Going to production

Do these steps for each new gateway:

1. Pay a small amount with a real card, and find the payment in the gateway's panel.
2. Cancel a payment, and open the callback of a paid one twice.
3. Register your server's IP address and your domain in the gateway's panel.
4. If you have several servers, use a cache that they share, such as Redis. The package keeps its locks, access tokens, and sent refunds there, so don't clear it while you have open refunds. Laravel's `database` cache in PHP never deletes an expired row that nothing reads again. With it, delete the rows of `cache` whose `expiration` has passed once a day.
5. Run the [job](#lost-answers) for `pending` and `unknown` payments.

If a gateway returns something that its documentation doesn't have, please [open an issue](https://github.com/spirket/laravel-pardakht/issues) with the line from the log.

## Migrating from shetabit/payment

If your application uses `shetabit/payment` or `shetabit/multipay`, you can move it one step at a time. Both packages can be installed together, because their configuration files, facades, and classes have different names.

### Moving the settings

Install this package, and copy your keys from `config/payment.php` to `.env`. This table has the gateways whose names or keys are different:

| Gateway | Name in multipay | Key in multipay | Variable here |
| --- | --- | --- | --- |
| `zarinpal` | `zarinpal` | `merchantId` | `ZARINPAL_MERCHANT_ID` |
| `zibal` | `zibal` | `merchantId` | `ZIBAL_MERCHANT` |
| `mellat` | `behpardakht` | `terminalId`, `username`, `password` | `MELLAT_TERMINAL_ID`, `MELLAT_USERNAME`, `MELLAT_PASSWORD` |
| `saman` | `sep` | `terminalId` | `SAMAN_TERMINAL_ID` |
| `parsian` | `parsian` | `merchantId` | `PARSIAN_PIN` |
| `pasargad` | `pasargad` | `userName`, `password`, `terminalCode` | `PASARGAD_USERNAME`, `PASARGAD_PASSWORD`, `PASARGAD_TERMINAL_NUMBER` |
| `irankish` | `irankish` | `terminalId`, `acceptorId`, `password`, `pubKey` | `IRANKISH_TERMINAL_ID`, `IRANKISH_ACCEPTOR_ID`, `IRANKISH_PASSWORD`, `IRANKISH_PUBLIC_KEY` |
| `jibit` | `jibit` | `apiKey`, `apiSecret` | `JIBIT_API_KEY`, `JIBIT_SECRET_KEY` |
| `vandar` | `vandar` | `merchantId` | `VANDAR_API_KEY` |
| `payping` | `payping` | `merchantId` | `PAYPING_TOKEN` |
| `nextpay` | `nextpay` | `merchantId` | `NEXTPAY_API_KEY` |
| `shepa` | `shepa` | `merchantId` | `SHEPA_API_KEY` |
| `parspal` | `parspal` | `merchantId` | `PARSPAL_API_KEY` |
| `bitpay` | `bitpay` | `api_token` | `BITPAY_API_KEY` |
| `etebarino` | `etebarino` | `merchantId`, `terminalId` | `ETEBARINO_MERCHANT_CODE`, `ETEBARINO_TERMINAL_CODE` |

The other gateways keep the names of their keys, such as `SADAD_TERMINAL_ID` for `terminalId`. [Gateways](#gateways) has all of them. IranDargah needs a new token from its panel. A gateway that this package doesn't have, such as `atipay` or `paypal`, can stay on the old package, or you can [add it yourself](#custom-gateways).

### Changing the start

An amount in multipay is in the `currency` of the gateway in `config/payment.php`, which is toman for some gateways and rial for others. Here, the unit is in the code. Check that setting before you write `toman` or `rial`:

```php
// Before
$invoice = (new Invoice)->amount(250_000);

return Payment::via('zarinpal')
    ->callbackUrl(route('payments.callback', $order))
    ->purchase($invoice, fn ($driver, $transactionId) => $order->update(['transaction_id' => $transactionId]))
    ->pay()
    ->render();
```

```php
// After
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

Save the whole payment, and not only its transaction ID. Add a [JSON column](#preparing-the-order) named `payment` to your table for it. In place of `toJson()`, give your front end [`redirectUrl` and `redirectFields`](#redirecting-from-an-spa).

### Changing the verification

```php
// Before
try {
    $receipt = Payment::via('zarinpal')->amount(250_000)->transactionId($order->transaction_id)->verify();
    $code = $receipt->getReferenceId();
} catch (InvalidPaymentException $e) {
    $error = $e->getMessage();
}
```

```php
// After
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

The payment has its own gateway and amount, so you don't repeat them. `verify` also compares the callback with the payment. `settle` does nothing at the gateways that don't need it. The whole method is in [Verifying the payment](#verifying-the-payment).

| multipay | This package |
| --- | --- |
| `getReferenceId()` | `$payment->trackingCode` |
| `getDetails()` | `$payment->card`, `$payment->reference`, and `$payment->meta` |
| `PurchaseFailedException`, `InvalidPaymentException` | `PaymentException`, with the same [codes](#error-codes) for every gateway in `$e->reason` |
| `PreviouslyVerifiedException` | No exception: the payment is paid, and `$payment->alreadyVerified` is `true` |
| `TimeoutException` | `PaymentException`, and the status of the payment is `unknown` |
| `refund($amount)` | `Pardakht::refund($payment, new Refund('r-1001', $amount))` |
| `cancel()` | `Pardakht::reverse($payment)` |
| `inquiry()` | `Pardakht::status($payment)` |
| `InvoicePurchasedEvent`, `InvoiceVerifiedEvent` | [`OperationFinished`](#events) |
| The `local` driver | [The `fake` gateway](#using-the-fake-gateway) |

> [!WARNING]
> A payment with the status `unknown` may have been paid. Don't tell the customer that it failed. [Verify it again](#lost-answers) from a job.

### Payments that are already open

A payment that the old package started must also be verified and refunded by it, because this package doesn't have its data. Follow these steps:

1. Give the new callback a route of its own, and keep the old one.
2. Start every new payment with this package.
3. When the old payments are finished, and you no longer need to refund them, remove the old route and run `composer remove shetabit/payment`.

## Upgrading

The [changelog](https://github.com/spirket/laravel-pardakht/blob/main/CHANGELOG.md) has every change. These versions need a change in your application:

### Upgrading to 0.9.2

- **Stored payments:** if you use `PARDAKHT_STORE=true`, [publish the migrations](#creating-the-tables) again and run them. A new one adds two indexes, and the file that you have stays as it is. On PostgreSQL with millions of payments, run it at a quiet hour, because it blocks writes to the tables until it ends.
- **Refunds:** give each refund of a payment its own ID. A second refund with the same ID isn't sent, and gets the answer of the first. After `unknown`, ask for the status of the refund.
- **Payouts:** a payout that another request is sending is `in_progress` and keeps its status. It was `failed` before.

### Upgrading to 0.9

- **Stored payments:** if you use `PARDAKHT_STORE=true`, [publish the migration](#creating-the-tables). Keep the name of the file, so that a database that already has the tables doesn't create them again.
- **Default gateway:** without `PARDAKHT_GATEWAY`, an order that names no gateway now goes to the first gateway that takes its amount.
- **Go:** the interface of a gateway with payouts is now named `PayoutSender`. `Payer` is the person who pays.
- **Custom gateways:** read the mobile number from `order.Mobile()` in Go, or `order.mobile()` in Rust and PHP. It includes the mobile number of the payer.

### Upgrading to 0.4

- **IranDargah:** create a token in its panel, and set `IRANDARGAH_TOKEN` in place of `IRANDARGAH_MERCHANT_ID`. In code, the field is `Token` or `token`. In PHP, if you published `config/pardakht.php`, rename `merchant_id` to `token` there. Upgrade when no payment is open, because a payment that started before may fail to verify.

## License

A [Spirket](https://spirket.github.io) package, made by [Morteza Negahi](https://github.com/m-negahi). [MIT](LICENSE).
