# درگاه‌های پرداخت ایرانی برای لاراول: سامان، زرین‌پال، زیبال و ۲۹ درگاه دیگر

۳۲ درگاه، متغیرهایی که هر کدام لازم دارد، محدودیت‌هایش و کارهایی که بعد از پرداخت می‌تواند بکند.

همه‌ی درگاه‌ها پرداخت می‌گیرند (`start`) و آن را تأیید می‌کنند (`verify`). جدول می‌گوید با هر درگاه چه کارهای دیگری می‌توانید بکنید:

- **لغو پرداخت (`reverse`)** کمی بعد از پرداخت، کل پول را به مشتری برمی‌گرداند. مثلاً وقتی کالا تمام شده است.
- **پس دادن پول (`refund`)** بعداً هم کار می‌کند، برای کل پول یا بخشی از آن. مثلاً وقتی مشتری کالا را مرجوع می‌کند.
- **پرسیدن وضعیت (`status`)** می‌گوید پرداخت انجام شده یا نه، و چیزی را عوض نمی‌کند. وقتی به کار می‌آید که پاسخ درگاه نرسیده است.

در جدول:

- **✓** یعنی با پکیج انجامش می‌دهید. نوشته‌ی کنارش محدودیت خود درگاه است.
- **در پکیج نیست** یعنی درگاه آن را دارد، ولی باید در پنل درگاه یا با API خودش انجامش دهید. مستنداتش عمومی نیست، چیزی می‌خواهد که در پرداخت نیست، یا هنوز اضافه‌اش نکرده‌ایم.
- **—** یعنی در مستندات خود درگاه نیست.
- **?** یعنی مستندات کامل درگاه را پیدا نکردیم، پس شاید آن را داشته باشد. از خود درگاه بپرسید.

| درگاه | لغو پرداخت | پس دادن پول | پرسیدن وضعیت | کارهای دیگر |
| --- | --- | --- | --- | --- |
| **بانک‌ها** | | | | |
| `saman` | ✓ تا ۵۰ دقیقه بعد | — | — | — |
| `mellat` | ✓ قبل از تسویه، تا ۳ ساعت | ✓ کل پول یا بخشی، بعد از تسویه | ✓ | ✓ تسویه |
| `parsian` | ✓ | در پکیج نیست | ? | ? |
| `sadad` | ? | در پکیج نیست | ? | ? |
| `pasargad` | ✓ قبل از تأیید | در پکیج نیست | ✓ | — |
| `irankish` | ✓ فقط همان روز | — | ✓ | — |
| `asanpardakht` | ✓ قبل از تسویه | — | — | ✓ تسویه |
| `sepehr` | ✓ | ? | ? | ? |
| **پرداخت‌یارها** | | | | |
| `zarinpal` | ✓ تا ۳۰ دقیقه بعد | ✓ کل پول یا بخشی | ✓ | — |
| `zibal` | — | ✓ کل پول یا بخشی | ✓ | — |
| `jibit` | ✓ فقط بعضی حساب‌ها | ✓ کل پول یا بخشی | ✓ | ✓ استعلام، واریز به شبا |
| `vandar` | — | ✓ کل پول یا بخشی | ✓ | ✓ استعلام، واریز به شبا |
| `payping` | ✓ تا ۳۰ دقیقه بعد | — | ✓ | — |
| `nextpay` | ✓ تا ۲۰ دقیقه بعد | — | — | ✓ استعلام، واریز به شبا |
| `aqayepardakht` | — | — | ✓ | ✓ واریز به شبا |
| `novinopay` | — | — | — | — |
| `sepal` | — | — | ✓ | — |
| `paystar` | — | — | ✓ | — |
| `bitpay` | ? | ? | ? | ? |
| `shepa` | — | ✓ کل پول یا بخشی | — | — |
| `parspal` | — | — | ✓ | — |
| `irandargah` | — | در پکیج نیست | ✓ | — |
| `payfa` | ? | ? | ? | ? |
| `sepordeh` | — | — | ✓ تا ۲۴ ساعت بعد | — |
| **خرید اقساطی (BNPL)** | | | | |
| `digipay` | — | ✓ کل پول یا بخشی | — | ✓ اعلام تحویل |
| `torobpay` | — | ✓ فقط کل پول | ✓ | ✓ تسویه، کم کردن مبلغ، امکان خرید اقساطی |
| `snapppay` | ✓ قبل از تسویه | ✓ فقط کل پول | ✓ | ✓ تسویه، کم کردن مبلغ، امکان خرید اقساطی |
| `azki` | ✓ | ? | ✓ | ? |
| `tara` | ? | ? | ? | ? |
| `bajet` | ? | ? | ✓ | ? |
| `vibe` | ? | ? | ? | ? |
| `etebarino` | ? | ? | ? | ? |

معنی **کارهای دیگر**:

- **تسویه (settle)** بعد از تأیید، پرداخت را تمام می‌کند. بدون آن ممکن است پول به مشتری برگردد.
- **اعلام تحویل (deliver)** به سرویس خبر می‌دهد که کالا به دست مشتری رسیده است.
- **کم کردن مبلغ (update)** بعد از خرید، مبلغ سفارش را کم می‌کند. مثلاً وقتی مشتری یکی از کالاها را پس می‌دهد.
- **امکان خرید اقساطی** می‌گوید مشتری می‌تواند این مبلغ را قسطی بخرد یا نه.
- **[استعلام](../inquiries/index.md)** می‌گوید کارت، شبا یا موبایل مال کیست.
- **[واریز به شبا](../payouts/index.md)** از حساب شما به یک شبا پول می‌فرستد.

کاری که اینجا ✓ ندارد خطای `unsupported` می‌دهد و درخواستی فرستاده نمی‌شود.

بعضی از این‌ها شرط دارند:

- **پاسارگاد** فقط تا قبل از تأیید پرداخت را لغو می‌کند، چون تأیید آن را همان لحظه قطعی می‌کند. بعد از آن برگشت پول دارد، ولی شماره‌ی کامل کارت مشتری را می‌خواهد که در هیچ پرداختی نیست.
- **ملت** فقط پول پرداختی را برمی‌گرداند که تسویه‌اش کرده‌اید، از اعتباری که فروشگاه شما آنجا دارد؛ اگر کافی نباشد خطای `insufficient_balance` می‌دهد. ممکن است برای ترمینال شما روشن نباشد، پس از به‌پرداخت بخواهید. یک پرداخت می‌تواند چند برگشت داشته باشد، تا سقف مبلغش. شناسه‌ی برگشت نباید شناسه‌ی یک سفارش هم باشد. ملت برگشت را فقط با شماره‌ای که در پاسخش داده پیدا می‌کند: اگر آن پاسخ گم شود برگشت `unknown` می‌ماند، و قبل از فرستادن دوباره باید یک نفر پنل ملت را ببیند. `RefundStatus` از روی راهنمای قدیمی‌تر بانک (سال ۲۰۱۰) است.
- **سداد و پارسیان** برگشت پول دارند، ولی به شکل سرویسی جدا با حساب خودش. برای سداد، دو پکیج متن‌بازی که صدایش می‌زنند آدرس و امضای متفاوتی دارند، و برای پارسیان فقط یک پکیج هست. با پول حدس نمی‌زنیم، پس این‌ها منتظر مستنداتشان می‌مانند.
- **ایران‌کیش** پرداختی را هم که مشتری‌اش برنگشته پیدا می‌کند. اگر وضعیتش `pending` بود یعنی مشتری پرداخت کرده و شما تأیید نکرده‌اید: تأیید را با همان پرداختی که وضعیت برگردانده و بدون callback صدا بزنید. پرداختی که کسی پولش را نداده خطا می‌دهد، مثل `in_progress`.
- **ایران‌کیش و سپهر** فقط برای ترمینالی لغو می‌کنند که اجازه‌اش را دارد. آن را از بانک بخواهید. ایران‌کیش تا ساعت ۲۳:۴۵ همان روز لغو می‌کند.
- **آسان‌پرداخت** تا قبل از تسویه لغو می‌کند، و ۳ ساعت بعد از پرداخت خودش تسویه می‌کند.
- **زرین‌پال** برای برگشت پول `ZARINPAL_ACCESS_TOKEN` و `ZARINPAL_TERMINAL_ID` می‌خواهد، و محیط تستش آن را ندارد. این از روی SDKهای خود زرین‌پال نوشته شده، چون مستنداتش الان صفحه‌ای برای برگشت پول ندارد. بعداً نمی‌تواند بگوید برگشت به کجا رسید، پس `RefundStatus` خطای `unsupported` می‌دهد. اگر برگشتی `unknown` شد، قبل از فرستادن دوباره پنل زرین‌پال را ببینید.
- **زیبال** پول را از حساب بانکی شرکت شما که به آن وصل است برمی‌گرداند، و `ZIBAL_ACCESS_TOKEN` و `ZIBAL_ACCOUNT_ID` می‌خواهد. اگر کل پرداخت را برگردانید و بانک هنوز بتواند، پول همان لحظه برمی‌گردد.
- **شپا** پول را از موجودی سرویس استردادش برمی‌گرداند، که باید از شپا بخواهید روشنش کند. بعداً نمی‌تواند بگوید برگشت به کجا رسید، پس `RefundStatus` خطای `unsupported` می‌دهد.
- **ایران‌درگاه** برگشت پول دارد، ولی مستنداتش فقط آدرس آن را گفته و فیلدهایش را نه.
- **پی‌پینگ** فقط وضعیت پرداخت موفق را توضیح داده، و بقیه با شماره‌ی خودش `unknown_error` می‌آیند. فقط پرداختی را لغو می‌کند که با `isReversible` در `extra` سفارش شروع شده باشد.
- **وندار** فقط پول پرداخت‌هایی را برمی‌گرداند که از سامان یا به‌پرداخت رد شده‌اند.
- **آقای پرداخت** برای وضعیت `AQAYEPARDAKHT_ACCOUNT` و `AQAYEPARDAKHT_CODE` می‌خواهد. فقط می‌گوید مشتری پرداخت کرده و نمی‌گوید شما تأییدش کرده‌اید یا نه، پس پرداخت تا وقتی تأییدش کنید `pending` می‌ماند. پرداختی که انجام نشده خطای `in_progress` می‌دهد.

## بانک‌ها

| اسم | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- |
| `saman` | | ۳۰ دقیقه |
| `mellat` | | |
| `parsian` | | |
| `sadad` | | |
| `pasargad` | | ۱۰ دقیقه |
| `irankish` | | |
| `asanpardakht` | | ۳۰ دقیقه |
| `sepehr` | | |

خانه‌ی خالی یعنی محدودیتی نمی‌شناسیم. مبلغ خارج از محدوده، قبل از فرستادن هر درخواستی خطای `amount_out_of_range` می‌دهد.

خط‌های درگاه خودتان را در `.env` بگذارید:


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


درباره‌ی سامان سه چیز را بدانید:

- آی‌پی سرورتان را به سامان بدهید، وگرنه هیچ پرداختی شروع نمی‌شود.
- مشتری با فرمی به درگاه می‌رود که مرورگر آن را می‌فرستد، پس از redirect خود پکیج استفاده کنید، یا [فرم را خودتان بفرستید](../pay/#spa). صفحه‌ی پرداخت فقط وقتی باز می‌شود که مرورگر بگوید از کدام سایت آمده است، پس `Referrer-Policy: no-referrer` نفرستید.
- سامان پرداخت را با رسیدی می‌شناسد که در callback می‌آید. اگر مشتری برنگردد رسیدی نیست، پس تأیید خطای `in_progress` می‌دهد و سامان بعد از ۳۰ دقیقه پول را برمی‌گرداند. پکیج رسیدی را که در یک روز گذشته برای پرداخت دیگری آمده باشد قبول نمی‌کند. این را در cache نگه می‌دارد، پس cache باید بین همه‌ی سرورهایتان مشترک باشد.

ترمینالی که بلوپی دارد تنظیمی نمی‌خواهد: پرداخت به آدرسی می‌رود که سامان جواب می‌دهد.

بیشتر بانک‌های دیگر هم آی‌پی سرورتان را می‌خواهند، و این‌ها را هم بدانید:

- **ملت و آسان‌پرداخت** بعد از تأیید وضعیت `verified` می‌دهند و اگر کسی تسویه نکند پول را برمی‌گردانند. تسویه را همیشه صدا بزنید، مثل نمونه‌ی بالا.
- **شماره‌ی سفارش در بانک:** ملت، پارسیان، سداد، پاسارگاد، ایران‌کیش، آسان‌پرداخت، سپهر، بیت‌پی و اعتبارینو فقط عدد می‌گیرند. اگر شناسه‌ی شما عددی تا ۱۵ رقم باشد همان فرستاده می‌شود، وگرنه پکیج ۱۵ رقم از روی آن می‌سازد که همیشه یکی است. در Go، `pardakht.Number(id)` آن را نشان می‌دهد.
- **ایران‌کیش** یک کلید عمومی می‌دهد. متن PEM را در `.env` در یک خط بگذارید، داخل گیومه و با `\n` به جای پایان هر خط.
- **سپهر** روی پورت 8081 کار می‌کند، پس فایروال سرورتان باید اجازه‌ی خروج به آن را بدهد.

## پرداخت‌یارها

| اسم | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- |
| `zarinpal` | تا ۱۰۰٬۰۰۰٬۰۰۰ | |
| `zibal` | ۱۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `jibit` | ۵۰۰ تا ۲۰۰٬۰۰۰٬۰۰۰ | |
| `vandar` | از ۱۰۰ | ۲۰ دقیقه |
| `payping` | | ۱۰ دقیقه |
| `nextpay` | | ۱۰ دقیقه |
| `aqayepardakht` | ۱٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `novinopay` | ۲٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `sepal` | از ۱۰٬۰۰۰ | |
| `paystar` | ۱۰٬۰۰۰ تا ۵۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `bitpay` | از ۱۰۰ | |
| `shepa` | | ۱۵ دقیقه |
| `parspal` | | |
| `irandargah` | ۱۰٬۰۰۰ تا ۴۰۰٬۰۰۰٬۰۰۰ | |
| `payfa` | | |
| `sepordeh` | | |

خط‌های درگاه خودتان را در `.env` بگذارید:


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


**refresh token وندار** برای برگشت پول، استعلام و واریز لازم است و مراقبت می‌خواهد:

- اولین توکن را از پنل وندار بگیرید. وندار با هر استفاده آن را عوض می‌کند، پس بعد از بار اول، تازه‌ترین توکن فقط در cache است. از cacheی استفاده کنید که داده‌اش را نگه دارد و بین همه‌ی سرورهایتان مشترک باشد، مثل Redis.
- اگر ۱۰ روز استفاده نشود تمام می‌شود. روزی یک بار از scheduler [موجودی](../payouts/index.md) را بپرسید تا هیچ‌وقت تمام نشود.
- اگر cache پاک شد، یک توکن تازه از پنل در `.env` بگذارید.

برگشت پول در وندار از کیف پول شما کم می‌شود، و اگر پاسخش گم شود نمی‌شود دوباره آن را پرسید. در این حالت برگشت `unknown` است، و قبل از فرستادن دوباره باید یک نفر پنل وندار را ببیند.

## سرویس‌های اعتباری

| اسم | مبلغ (تومان) | مهلت تأیید |
| --- | --- | --- |
| `digipay` | | ۳ دقیقه |
| `torobpay` | ۲۰٬۰۰۰ تا ۱۰۰٬۰۰۰٬۰۰۰ | ۱۰ دقیقه |
| `snapppay` | | |
| `azki` | | |
| `tara` | | |
| `bajet` | | |
| `vibe` | | |
| `etebarino` | | |

خط‌های درگاه خودتان را در `.env` بگذارید:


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


این که هر کدام چه چیزی از سفارش می‌خواهد در [خرید اقساطی](../bnpl/index.md) آمده است.

## هر درگاه از روی چه نوشته شده است

| | |
| --- | --- |
| مستندات خودش | سامان، زرین‌پال، زیبال، جیبیت، وندار، پی‌پینگ، نکست‌پی، آقای پرداخت، نوینو، سپال، پی‌استار، شپا، پارس‌پال، ایران درگاه، سپرده، پاسارگاد، ایران‌کیش، آسان‌پرداخت، دیجی‌پی، ترب‌پی و ملت |
| کد پکیج‌های متن‌باز دیگری که با آن کار می‌کنند | پارسیان، سداد، سپهر، بیت‌پی، پی‌فا، اسنپ‌پی، ازکی‌وام، تارا، باجت، وایب و اعتبارینو |

ملت از روی راهنمای خود به‌پرداخت، نسخه‌ی ۱٫۲۹ از سال ۱۴۰۲، نوشته شده که یک پروژه‌ی متن‌باز دیگر نگهش داشته است. وضعیت پرداخت ایران‌کیش از روی سه پکیج متن‌باز است که با هم یکی‌اند. از گروه دوم مستندات کاملی پیدا نکردیم: بیشترشان آن را فقط به پذیرنده‌های خودشان می‌دهند. کدی که در آن‌ها نباشد `unknown_error` می‌آید. اگر مستندات را دارید یا فرقی دیدید، لطفاً [یک issue باز کنید](https://github.com/spirket/laravel-pardakht/issues).

آیدی‌پی و Pay.ir نیستند، چون پکیج‌های دیگر آن‌ها را حذف کرده‌اند.

