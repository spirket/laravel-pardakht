# Migrate from shetabit/payment (multipay) to Laravel Pardakht

Move a Laravel application from shetabit/payment or shetabit/multipay: the settings of each gateway, the start, the verification, and open payments.

If your application uses `shetabit/payment` or `shetabit/multipay`, you can move it one step at a time. Both packages can be installed together, because their configuration files, facades, and classes have different names.

## Moving the settings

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

The other gateways keep the names of their keys, such as `SADAD_TERMINAL_ID` for `terminalId`. [Gateways](../gateways/index.md) has all of them. IranDargah needs a new token from its panel. A gateway that this package doesn't have, such as `atipay` or `paypal`, can stay on the old package, or you can [add it yourself](../custom/index.md).

## Changing the start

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

Save the whole payment, and not only its transaction ID. Add a [JSON column](../pay/#column) named `payment` to your table for it. In place of `toJson()`, give your front end [`redirectUrl` and `redirectFields`](../pay/#spa).

## Changing the verification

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

The payment has its own gateway and amount, so you don't repeat them. `verify` also compares the callback with the payment. `settle` does nothing at the gateways that don't need it. The whole method is in [Verifying the payment](../pay/#callback).

| multipay | This package |
| --- | --- |
| `getReferenceId()` | `$payment->trackingCode` |
| `getDetails()` | `$payment->card`, `$payment->reference`, and `$payment->meta` |
| `PurchaseFailedException`, `InvalidPaymentException` | `PaymentException`, with the same [codes](../errors/#codes) for every gateway in `$e->reason` |
| `PreviouslyVerifiedException` | No exception: the payment is paid, and `$payment->alreadyVerified` is `true` |
| `TimeoutException` | `PaymentException`, and the status of the payment is `unknown` |
| `refund($amount)` | `Pardakht::refund($payment, new Refund('r-1001', $amount))` |
| `cancel()` | `Pardakht::reverse($payment)` |
| `inquiry()` | `Pardakht::status($payment)` |
| `InvoicePurchasedEvent`, `InvoiceVerifiedEvent` | [`OperationFinished`](../events/index.md) |
| The `local` driver | [The `fake` gateway](../tests/#use) |

> [!WARNING]
> A payment with the status `unknown` may have been paid. Don't tell the customer that it failed. [Verify it again](../lost/index.md) from a job.

## Payments that are already open

A payment that the old package started must also be verified and refunded by it, because this package doesn't have its data. Follow these steps:

1. Give the new callback a route of its own, and keep the old one.
2. Start every new payment with this package.
3. When the old payments are finished, and you no longer need to refund them, remove the old route and run `composer remove shetabit/payment`.

