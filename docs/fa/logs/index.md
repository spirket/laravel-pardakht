# لاگ پرداخت‌ها

همه‌ی درخواست‌ها، پاسخ‌ها و callbackها در لاگ، بدون کلید، توکن یا شماره‌ی کامل کارت.

هر callback، درخواست و عملیات یک خط در لاگ با فیلدهای جداگانه دارد:


```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```


- نتیجه‌ی `unknown` با سطح error، مشکل حساب یا درخواست شما با سطح warning و پرداخت نکردن مشتری با سطح info ثبت می‌شود.
- برای ثبت متن درخواست‌ها و پاسخ‌ها، `PARDAKHT_LOG_BODIES=true` را تنظیم کنید.
- کلید، توکن، رمز، آدرس و نام هیچ‌وقت در لاگ نمی‌آیند. از کارت و شماره‌ی موبایل فقط رقم‌های اول و آخر می‌ماند.
- در PHP، با `PARDAKHT_LOG_CHANNEL` می‌توانید این خط‌ها را به یک کانال جداگانه بفرستید.

