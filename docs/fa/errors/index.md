# خطاهای پرداخت

حدود ۶۵۰ کد درگاه‌ها به ۳۳ کد تبدیل می‌شوند، و کد و پیام خود بانک هم کنارشان هست.

همه‌ی کارها یک نوع خطا می‌دهند:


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


| کد | |
| --- | --- |
| `invalid_ip`، `invalid_merchant`، `invalid_merchant_or_ip`، `invalid_credentials`، `merchant_inactive`، `not_allowed`، `invalid_callback_url` | **حساب یا تنظیمات شما.** یک نفر باید درستش کند |
| `invalid_request`، `amount_out_of_range`، `duplicate_order`، `too_many_requests`، `unsupported` | **درخواست.** پولی کم نشده است |
| `canceled`، `not_paid`، `payer_mismatch`، `customer_not_eligible` | **مشتری** پرداخت نکرد، کارتش مال [پرداخت‌کننده](../payer/index.md) نبود، یا سرویس اعتباری او را نپذیرفت |
| `payment_not_found`، `callback_mismatch`، `amount_mismatch`، `verify_expired`، `invalid_state`، `in_progress` | **پرداخت** این کار را نمی‌تواند، یا الان نمی‌تواند. بعد از `verify_expired` پول به مشتری برمی‌گردد |
| `refund_not_allowed`، `refund_expired`، `refund_exceeds_payment`، `refund_not_found`، `refund_failed` | **برگشت پول** |
| `not_found`، `insufficient_balance` | **استعلام یا واریز.** شرکت چیزی با این شماره ندارد، یا حساب شما نزد آن پول کافی ندارد |
| `gateway_error`، `gateway_unreachable`، `unknown_result`، `unknown_error` | **درگاه.** بعد از `gateway_unreachable` چیزی عوض نشده است. بعد از بقیه شاید شده باشد |

کدی که نمی‌شناسیم `unknown_error` است، همراه کد و پیام بانک. پکیج هیچ‌وقت حدس نمی‌زند.

