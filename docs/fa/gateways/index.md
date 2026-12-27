# درگاه‌های پرداخت ایرانی برای لاراول: سامان، زرین‌پال، زیبال و ۲۹ درگاه دیگر

۳۲ درگاه، متغیرهایی که هر کدام لازم دارد، محدودیت‌هایش و کارهایی که بعد از پرداخت می‌تواند بکند.

شروع و تأیید در همه‌ی درگاه‌ها هست. بقیه به سرویس بستگی دارد:

| | لغو (reverse) | برگشت پول (refund) | وضعیت (status) | بقیه |
| --- | --- | --- | --- | --- |
| `saman` | تا ۵۰ دقیقه | | | |
| `mellat` | قبل از تسویه | | | تسویه |
| `parsian` | ✓ | | | |
| `sadad` | | | | |
| `pasargad` | ✓ | | | |
| `irankish` | | | | |
| `asanpardakht` | قبل از تسویه | | | تسویه |
| `sepehr` | | | | |
| `zarinpal` | تا ۳۰ دقیقه | | ✓ | |
| `zibal` | | | ✓ | |
| `jibit` | بعضی حساب‌ها | کل یا بخشی | ✓ | |
| `vandar` | | کل یا بخشی | ✓ | |
| `payping` | تا ۳۰ دقیقه | | | |
| `nextpay` | تا ۲۰ دقیقه | | | |
| `aqayepardakht` | | | | |
| `novinopay` | | | | |
| `sepal` | | | ✓ | |
| `paystar` | | | ✓ | |
| `bitpay` | | | | |
| `shepa` | | | | |
| `parspal` | | | | |
| `irandargah` | | | | |
| `payfa` | | | | |
| `sepordeh` | | | | |
| `digipay` | | کل یا بخشی | | تحویل (deliver) |
| `torobpay` | | کل | ✓ | تسویه، ویرایش سفارش، امکان خرید |
| `snapppay` | قبل از تسویه | کل | ✓ | تسویه، ویرایش سفارش، امکان خرید |
| `azki` | ✓ | | ✓ | |
| `tara` | | | | |
| `bajet` | | | ✓ | |
| `vibe` | | | | |
| `etebarino` | | | | |

هر کار دیگری خطای `unsupported` می‌دهد و درخواستی فرستاده نمی‌شود. پی‌پینگ فقط پرداختی را لغو می‌کند که با `isReversible` در `extra` سفارش شروع شده باشد. وندار فقط پول پرداخت‌هایی را برمی‌گرداند که از سامان یا به‌پرداخت رد شده‌اند.

## بانک‌ها

| اسم | متغیرها | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- | --- |
| `saman` | `SAMAN_TERMINAL_ID` | | ۳۰ دقیقه |
| `mellat` | `MELLAT_TERMINAL_ID`، `MELLAT_USERNAME`، `MELLAT_PASSWORD` | | |
| `parsian` | `PARSIAN_PIN` | | |
| `sadad` | `SADAD_MERCHANT_ID`، `SADAD_TERMINAL_ID`، `SADAD_KEY` | | |
| `pasargad` | `PASARGAD_USERNAME`، `PASARGAD_PASSWORD`، `PASARGAD_TERMINAL_NUMBER`، `PASARGAD_URL` (اختیاری) | | |
| `irankish` | `IRANKISH_TERMINAL_ID`، `IRANKISH_ACCEPTOR_ID`، `IRANKISH_PASSWORD`، `IRANKISH_PUBLIC_KEY` | | |
| `asanpardakht` | `ASANPARDAKHT_USERNAME`، `ASANPARDAKHT_PASSWORD`، `ASANPARDAKHT_MERCHANT_CONFIG_ID` | | |
| `sepehr` | `SEPEHR_TERMINAL_ID` | | |

خانه‌ی خالی یعنی محدودیتی نمی‌شناسیم. مبلغ خارج از محدوده، قبل از فرستادن هر درخواستی خطای `amount_out_of_range` می‌دهد.

درباره‌ی سامان سه چیز را بدانید:

- آی‌پی سرورتان را به سامان بدهید، وگرنه هیچ پرداختی شروع نمی‌شود.
- مشتری با فرمی به درگاه می‌رود که مرورگر آن را می‌فرستد، پس از redirect خود پکیج استفاده کنید. صفحه‌ی پرداخت فقط وقتی باز می‌شود که مرورگر بگوید از کدام سایت آمده است، پس `Referrer-Policy: no-referrer` نفرستید.
- سامان پرداخت را با رسیدی می‌شناسد که در callback می‌آید. اگر مشتری برنگردد رسیدی نیست، پس تأیید خطای `in_progress` می‌دهد و سامان بعد از ۳۰ دقیقه پول را برمی‌گرداند. پکیج رسیدی را که در یک روز گذشته برای پرداخت دیگری آمده باشد قبول نمی‌کند. این را در cache نگه می‌دارد، پس cache باید بین همه‌ی سرورهایتان مشترک باشد.

ترمینالی که بلوپی دارد تنظیمی نمی‌خواهد: پرداخت به آدرسی می‌رود که سامان جواب می‌دهد.

بیشتر بانک‌های دیگر هم آی‌پی سرورتان را می‌خواهند، و این‌ها را هم بدانید:

- **ملت و آسان‌پرداخت** بعد از تأیید وضعیت `verified` می‌دهند و اگر کسی تسویه نکند پول را برمی‌گردانند. تسویه را همیشه صدا بزنید، مثل نمونه‌ی بالا.
- **شماره‌ی سفارش در بانک:** ملت، پارسیان، سداد، پاسارگاد، ایران‌کیش، آسان‌پرداخت، سپهر، بیت‌پی و اعتبارینو فقط عدد می‌گیرند. اگر شناسه‌ی شما عددی تا ۱۵ رقم باشد همان فرستاده می‌شود، وگرنه پکیج ۱۵ رقم از روی آن می‌سازد که همیشه یکی است. در Go، `pardakht.Number(id)` آن را نشان می‌دهد.
- **ایران‌کیش** یک کلید عمومی می‌دهد. متن PEM را در `.env` در یک خط بگذارید، داخل گیومه و با `\n` به جای پایان هر خط.
- **سپهر** روی پورت 8081 کار می‌کند، پس فایروال سرورتان باید اجازه‌ی خروج به آن را بدهد.

## پرداخت‌یارها

| اسم | متغیرها | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- | --- |
| `zarinpal` | `ZARINPAL_MERCHANT_ID`، `ZARINPAL_SANDBOX` | تا ۱۰۰٬۰۰۰٬۰۰۰ | |
| `zibal` | `ZIBAL_MERCHANT` (برای تست `zibal`) | ۱۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `jibit` | `JIBIT_API_KEY`، `JIBIT_SECRET_KEY`، و کلیدهای جدا برای [استعلام](../inquiries/index.md) و [واریز](../payouts/index.md) | ۵۰۰ تا ۲۰۰٬۰۰۰٬۰۰۰ | |
| `vandar` | `VANDAR_API_KEY`، و برای برگشت پول، [استعلام](../inquiries/index.md) و [واریز](../payouts/index.md) `VANDAR_BUSINESS`، `VANDAR_REFRESH_TOKEN` | از ۱۰۰ | ۲۰ دقیقه |
| `payping` | `PAYPING_TOKEN` | | ۱۰ دقیقه |
| `nextpay` | `NEXTPAY_API_KEY` | | ۱۰ دقیقه |
| `aqayepardakht` | `AQAYEPARDAKHT_PIN` (برای تست `sandbox`) | ۱٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `novinopay` | `NOVINOPAY_MERCHANT_ID` (برای تست `test`) | ۲٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `sepal` | `SEPAL_API_KEY`، `SEPAL_SANDBOX` | از ۱۰٬۰۰۰ | |
| `paystar` | `PAYSTAR_GATEWAY_ID`، `PAYSTAR_SIGN_KEY` | ۱۰٬۰۰۰ تا ۵۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `bitpay` | `BITPAY_API_KEY` | از ۱۰۰ | |
| `shepa` | `SHEPA_API_KEY`، `SHEPA_SANDBOX` | | |
| `parspal` | `PARSPAL_API_KEY`، `PARSPAL_SANDBOX` | | |
| `irandargah` | `IRANDARGAH_MERCHANT_ID`، `IRANDARGAH_SANDBOX` | از ۱٬۰۰۰ | |
| `payfa` | `PAYFA_API_KEY` | | |
| `sepordeh` | `SEPORDEH_MERCHANT_ID` | | |

**refresh token وندار** برای برگشت پول، استعلام و واریز لازم است و مراقبت می‌خواهد:

- اولین توکن را از پنل وندار بگیرید. وندار با هر استفاده آن را عوض می‌کند، پس بعد از بار اول، تازه‌ترین توکن فقط در cache است. از cacheی استفاده کنید که داده‌اش را نگه دارد و بین همه‌ی سرورهایتان مشترک باشد، مثل Redis.
- اگر ۱۰ روز استفاده نشود تمام می‌شود. روزی یک بار از scheduler [موجودی](../payouts/index.md) را بپرسید تا هیچ‌وقت تمام نشود.
- اگر cache پاک شد، یک توکن تازه از پنل در `.env` بگذارید.

برگشت پول در وندار از کیف پول شما کم می‌شود، و اگر پاسخش گم شود نمی‌شود دوباره آن را پرسید. در این حالت برگشت `unknown` است، و قبل از فرستادن دوباره باید یک نفر پنل وندار را ببیند.

## سرویس‌های اعتباری

| اسم | متغیرها | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- | --- |
| `digipay` | `DIGIPAY_CLIENT_ID`، `DIGIPAY_CLIENT_SECRET`، `DIGIPAY_USERNAME`، `DIGIPAY_PASSWORD`، `DIGIPAY_URL` (اختیاری) | | ۳ دقیقه |
| `torobpay` | `TOROBPAY_CLIENT_ID`، `TOROBPAY_CLIENT_SECRET`، `TOROBPAY_USERNAME`، `TOROBPAY_PASSWORD`، `TOROBPAY_URL` (اختیاری) | ۲۰٬۰۰۰ تا ۱۰۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `snapppay` | `SNAPPPAY_CLIENT_ID`، `SNAPPPAY_CLIENT_SECRET`، `SNAPPPAY_USERNAME`، `SNAPPPAY_PASSWORD`، `SNAPPPAY_URL` (اختیاری) | | |
| `azki` | `AZKI_MERCHANT_ID`، `AZKI_KEY`، `AZKI_URL` (اختیاری) | | |
| `tara` | `TARA_USERNAME`، `TARA_PASSWORD`، `TARA_SERVICE_ID` (اختیاری)، `TARA_URL` (اختیاری) | | |
| `bajet` | `BAJET_USERNAME`، `BAJET_PASSWORD`، `BAJET_TERMINAL_ID`، `BAJET_URL` (اختیاری) | | |
| `vibe` | `VIBE_API_KEY` | | |
| `etebarino` | `ETEBARINO_MERCHANT_CODE`، `ETEBARINO_TERMINAL_CODE`، `ETEBARINO_USERNAME`، `ETEBARINO_PASSWORD` | | |

این که هر کدام چه چیزی از سفارش می‌خواهد در [خرید اقساطی](../bnpl/index.md) آمده است.

## هر درگاه از روی چه نوشته شده است

| | |
| --- | --- |
| مستندات خودش | سامان، زرین‌پال، زیبال، جیبیت، وندار، پی‌پینگ، نکست‌پی، آقای پرداخت، نوینو، سپال، پی‌استار، دیجی‌پی و ترب‌پی |
| کد پکیج‌های متن‌باز دیگری که با آن کار می‌کنند | ملت، پارسیان، سداد، پاسارگاد، ایران‌کیش، آسان‌پرداخت، سپهر، بیت‌پی، شپا، پارس‌پال، ایران درگاه، پی‌فا، سپرده، اسنپ‌پی، ازکی‌وام، تارا، باجت، وایب و اعتبارینو |

گروه دوم مستندات را فقط به پذیرنده‌های خودشان می‌دهند. این‌ها را با دقت بیشتری تست کنید: ممکن است جزئیاتی عوض شده باشد، یا کدی در فهرست ما نباشد و `unknown_error` بیاید. اگر مستندات را دارید یا فرقی دیدید، لطفاً [یک issue باز کنید](https://github.com/spirket/laravel-pardakht/issues).

**هنوز اضافه نشده‌اند:** لندو و دیجی‌فای، چون اطلاعات کافی از سرویسشان پیدا نکردیم. آیدی‌پی و Pay.ir هم نیستند، چون پکیج‌های دیگر آن‌ها را حذف کرده‌اند.

