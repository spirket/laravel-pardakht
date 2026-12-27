# مدیریت خطاهای پرداخت در لاراول

نوع خطاها، ۳۳ کد پکیج و کد خود درگاه در کنار آن‌ها.

همه‌ی عملیات یک نوع خطا دارند که کد پکیج و کد خود درگاه را با هم دارد:


```go
payment, err := pardakht.Verify(ctx, payment, callback)
if failed, ok := errors.AsType[*pardakht.Error](err); ok {
	failed.Code        // pardakht.InvalidIP
	failed.Status      // وضعیت فعلی پرداخت؛ payment.Status هم همین است
	failed.BankCode    // "-62"، کد خود درگاه
	failed.BankMessage // پیام خود درگاه
}
```

```rust
if let Err(error) = verify(&payment, callback).await {
    error.code; // Code::InvalidIp
    error.status; // وضعیت فعلی پرداخت؛ کل آن در error.payment است
    error.bank_code; // "-62"، کد خود درگاه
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
    $e->bankCode;    // "-62"، کد خود درگاه
    $e->bankMessage; // پیام خود درگاه
}
```


## کدهای خطا

| کدها | علت |
| --- | --- |
| `invalid_ip`، `invalid_merchant`، `invalid_merchant_or_ip`، `invalid_credentials`، `merchant_inactive`، `not_allowed`، `invalid_callback_url` | **حساب یا تنظیمات شما.** یک نفر باید آن را درست کند |
| `invalid_request`، `amount_out_of_range`، `duplicate_order`، `too_many_requests`، `unsupported` | **درخواست.** پولی برداشت نشده است |
| `canceled`، `not_paid`، `payer_mismatch`، `customer_not_eligible` | **مشتری.** پرداخت نکرده، کارت او متعلق به [پرداخت‌کننده](../payer/index.md) نیست یا سرویس اعتباری او را نپذیرفته است |
| `payment_not_found`، `callback_mismatch`، `amount_mismatch`، `verify_expired`، `invalid_state`، `in_progress` | **پرداخت.** در وضعیتی نیست که این عملیات انجام شود. پس از `verify_expired` پول به مشتری برمی‌گردد |
| `refund_not_allowed`، `refund_expired`، `refund_exceeds_payment`، `refund_not_found`، `refund_failed` | **استرداد.** درگاه آن را رد کرده یا پیدا نکرده است |
| `not_found`، `insufficient_balance` | **استعلام یا واریز.** ارائه‌دهنده چیزی با این شماره ندارد یا موجودی حساب شما نزد آن کافی نیست |
| `gateway_error`، `gateway_unreachable`، `unknown_result`، `unknown_error` | **درگاه.** پس از `gateway_unreachable` چیزی تغییر نکرده است. پس از بقیه، ممکن است پرداخت تغییر کرده باشد |

اگر پکیج کدی را نشناسد، `unknown_error` را همراه کد و پیام خود درگاه می‌گیرید.

