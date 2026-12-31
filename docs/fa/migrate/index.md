# مهاجرت از shetabit/payment (multipay) به Laravel Pardakht

برنامه‌ی لاراولی خود را از shetabit/payment یا shetabit/multipay منتقل کنید: تنظیمات هر درگاه، شروع و تایید پرداخت و پرداخت‌های باز.

اگر برنامه‌ی شما از `shetabit/payment` یا `shetabit/multipay` استفاده می‌کند، می‌توانید آن را مرحله‌به‌مرحله منتقل کنید. هر دو پکیج هم‌زمان نصب می‌شوند، چون نام فایل تنظیمات، facade و کلاس‌هایشان با هم فرق دارد.

## انتقال تنظیمات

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

نام کلیدهای درگاه‌های دیگر همان است، مانند `SADAD_TERMINAL_ID` برای `terminalId`. فهرست کامل در بخش [درگاه‌ها](../gateways/index.md) آمده است. برای ایران‌درگاه باید از پنل آن یک توکن جدید بگیرید. درگاهی که در این پکیج نیست، مانند `atipay` یا `paypal`، می‌تواند روی پکیج قبلی بماند یا آن را [خودتان اضافه کنید](../custom/index.md).

## تغییر کد شروع

واحد مبلغ در multipay را مقدار `currency` همان درگاه در `config/payment.php` تعیین می‌کند که برای بعضی درگاه‌ها تومان و برای بعضی ریال است. در این پکیج واحد در خود کد نوشته می‌شود. پیش از نوشتن `toman` یا `rial` آن تنظیم را ببینید:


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


کل پرداخت را ذخیره کنید، نه فقط شناسه‌ی تراکنش را. برای آن یک [ستون JSON](../pay/index.md) به نام `payment` به جدول خود اضافه کنید. به جای `toJson()`، مقدارهای [`redirectUrl` و `redirectFields`](../pay/#spa) را به فرانت‌اند بدهید.

## تغییر کد تایید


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


درگاه و مبلغ در خود پرداخت هست و لازم نیست آن‌ها را دوباره بنویسید. متد `verify` اطلاعات callback را هم با پرداخت مقایسه می‌کند. متد `settle` در درگاه‌هایی که به آن نیاز ندارند کاری نمی‌کند. نمونه‌ی کامل در بخش [دریافت پرداخت](../pay/index.md) آمده است.

| multipay | این پکیج |
| --- | --- |
| `getReferenceId()` | `$payment->trackingCode` |
| `getDetails()` | `$payment->card`، `$payment->reference` و `$payment->meta` |
| `PurchaseFailedException`، `InvalidPaymentException` | `PaymentException`، با [کدهای یکسان](../errors/index.md) برای همه‌ی درگاه‌ها در `$e->reason` |
| `PreviouslyVerifiedException` | خطایی رخ نمی‌دهد: پرداخت انجام شده است و `$payment->alreadyVerified` مقدار `true` دارد |
| `TimeoutException` | `PaymentException`، و وضعیت پرداخت `unknown` است |
| `refund($amount)` | `Pardakht::refund($payment, new Refund('r-1001', $amount))` |
| `cancel()` | `Pardakht::reverse($payment)` |
| `inquiry()` | `Pardakht::status($payment)` |
| `InvoicePurchasedEvent`، `InvoiceVerifiedEvent` | [`OperationFinished`](../events/index.md) |
| درایور `local` | [درگاه `fake`](../tests/index.md) |

> [!WARNING]
> ممکن است پرداختی که وضعیت `unknown` دارد انجام شده باشد. به مشتری نگویید که پرداخت ناموفق بود و آن را از یک job [دوباره تایید کنید](../lost/index.md).

## پرداخت‌های باز

پرداختی که با پکیج قبلی شروع شده است باید با همان پکیج تایید و مسترد شود، چون این پکیج اطلاعات آن را ندارد. این مراحل را انجام دهید:

1. برای callback جدید یک مسیر جدا بسازید و مسیر قبلی را نگه دارید.
2. همه‌ی پرداخت‌های تازه را با این پکیج شروع کنید.
3. وقتی پرداخت‌های قبلی تمام شدند و دیگر به استرداد آن‌ها نیاز نداشتید، مسیر قبلی را حذف کنید و `composer remove shetabit/payment` را اجرا کنید.

