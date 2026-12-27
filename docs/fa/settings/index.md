# تنظیمات Laravel Pardakht

همه‌ی متغیرهای پکیج و مقدار پیش‌فرض هر کدام.

| متغیر | پیش‌فرض | |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | اولین درگاهی که پرداخت می‌گیرد | درگاه سفارشی که درگاه ندارد |
| `PARDAKHT_TIMEOUT` | `30` | حداکثر ثانیه برای هر درخواست |
| `PARDAKHT_LOG_BODIES` | `false` | متن درخواست و پاسخ را به لاگ اضافه می‌کند |
| `PARDAKHT_STORE` | `false` | پرداخت‌ها و رویدادها را در دو جدول نگه می‌دارد |
| `PARDAKHT_FAKE` | `false` | در PHP درگاه `fake` را روشن می‌کند |
| `PARDAKHT_LOG_CHANNEL` | کانال لاراول | در PHP کانال لاگ |
| `PARDAKHT_CACHE_STORE` | cache لاراول | در PHP محل cache |

در PHP فایل config را با `php artisan vendor:publish --tag=pardakht-config` بگیرید.

