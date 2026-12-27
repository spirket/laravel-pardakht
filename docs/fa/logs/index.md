# لاگ همه‌ی درخواست‌ها به درگاه

همه‌ی درخواست‌ها و پاسخ‌ها، بدون کلید، توکن و شماره‌ی کامل کارت.

هر callback، درخواست و عملیات یک خط است، با فیلدهای جدا:


```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```


- `unknown` سطح error دارد، مشکل حساب یا درخواست شما warning است، و مشتری‌ای که پرداخت نکرده فقط info است.
- `PARDAKHT_LOG_BODIES=true` متن درخواست و پاسخ را هم اضافه می‌کند.
- کلید، توکن، رمز، آدرس و اسم هیچ‌وقت در لاگ نیستند. از شماره‌ی کارت و موبایل فقط رقم‌های اول و آخر می‌ماند.
- در PHP، `PARDAKHT_LOG_CHANNEL` خط‌ها را به یک کانال جدا می‌فرستد.

