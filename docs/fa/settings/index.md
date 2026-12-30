# تنظیمات Laravel Pardakht

متغیرهای محیطی و مقادیر پیش‌فرض Laravel Pardakht برای درگاه‌های پرداخت، بازگشت از درگاه و ذخیرهٔ تراکنش‌ها را ببینید.

این متغیرها را در `.env` تنظیم کنید. متغیرهای هر درگاه در بخش [درگاه‌ها](../gateways/index.md) آمده است:

| متغیر | پیش‌فرض | توضیح |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | اولین درگاهی که مبلغ را می‌پذیرد | درگاه سفارشی که درگاه آن مشخص نشده است |
| `PARDAKHT_TIMEOUT` | `30` | حداکثر ثانیه برای هر درخواست |
| `PARDAKHT_LOG_BODIES` | `false` | متن درخواست‌ها و پاسخ‌ها را در لاگ ثبت می‌کند |
| `PARDAKHT_STORE` | `false` | پرداخت‌ها و ایونت‌ها را در [دو جدول](../stored/index.md) ذخیره می‌کند |
| `PARDAKHT_FAKE` | `false` | فقط در PHP. درگاه `fake` را فعال می‌کند |
| `PARDAKHT_LOG_CHANNEL` | کانال لاراول | فقط در PHP. کانال لاگ |
| `PARDAKHT_CACHE_STORE` | کش لاراول | فقط در PHP. محل کش |

در PHP می‌توانید فایل تنظیمات را منتشر کنید:


```sh
php artisan vendor:publish --tag=pardakht-config
```


[حساب‌های دیتابیس](../several/#accounts) بر درگاه‌های تنظیمات اولویت دارند.

