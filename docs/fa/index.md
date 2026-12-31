# اتصال درگاه پرداخت و خرید اقساطی به لاراول | Laravel Pardakht

با یک API به ۲۴ درگاه پرداخت ایرانی و ۸ سرویس خرید اقساطی وصل شوید. مراحل ثبت سفارش، بازگشت از درگاه و تأیید تراکنش را با مثال‌های PHP، Go و Rust ببینید.

۳۲ درگاه و سرویس اعتباری با یک نوع پرداخت، یک مجموعه خطا و قانون مشخص برای پاسخ‌هایی که نمی‌رسند.

- [نصب Laravel Pardakht در PHP، Go یا Rust](https://spirket.github.io/laravel-pardakht/fa/install/index.md): پکیج را به برنامه‌ای در Laravel برای PHP، Laravel Go یا Laravel Rust اضافه کنید و درگاه‌های آن را ثبت کنید.
- [دریافت پرداخت در لاراول با درگاه ایرانی](https://spirket.github.io/laravel-pardakht/fa/pay/index.md): پرداخت را شروع کنید، مشتری را به درگاه بفرستید و پس از بازگشت او پرداخت را تایید کنید.
- [درگاه‌های پرداخت ایرانی برای لاراول: سامان، زرین‌پال، زیبال و ۲۹ درگاه دیگر](https://spirket.github.io/laravel-pardakht/fa/gateways/index.md): ۳۲ درگاه پشتیبانی‌شده، امکانات و محدودیت‌های هر کدام و متغیرهایی که لازم دارد.
- [استفاده از چند درگاه پرداخت در لاراول](https://spirket.github.io/laravel-pardakht/fa/several/index.md): چند درگاه یا چند حساب از یک درگاه، از ‎.env‎ یا از دیتابیس خودتان.
- [صفحه‌ی انتخاب درگاه برای مشتری](https://spirket.github.io/laravel-pardakht/fa/checkout/index.md): درگاه‌هایی را که مبلغ سفارش را می‌پذیرند به مشتری نشان دهید.
- [بررسی پرداخت‌کننده: کد ملی، موبایل و کارت‌های مجاز](https://spirket.github.io/laravel-pardakht/fa/payer/index.md): بدانید پول از کارت خود مشتری آمده است یا نه، در درگاه‌هایی که می‌توانند آن را بررسی کنند.
- [خرید اقساطی با دیجی‌پی، ترب‌پی، اسنپ‌پی و ۵ سرویس دیگر](https://spirket.github.io/laravel-pardakht/fa/bnpl/index.md): با کالاها و مشخصات مشتری، پرداخت قسطی را از طریق یک سرویس اعتباری دریافت کنید.
- [استرداد، لغو و تسویه‌ی پرداخت](https://spirket.github.io/laravel-pardakht/fa/refunds/index.md): پول را برگردانید، پرداخت را لغو یا تسویه کنید و تحویل یا مرجوعی را به سرویس اعتباری اعلام کنید.
- [استعلام کارت، شبا و شاهکار با وندار، جیبیت و نکست‌پی](https://spirket.github.io/laravel-pardakht/fa/inquiries/index.md): صاحب یک کارت، شبا یا کد ملی را مشخص کنید و ببینید دو مشخصه متعلق به یک نفر است یا نه.
- [واریز به شبا با وندار، جیبیت، نکست‌پی و آقای پرداخت](https://spirket.github.io/laravel-pardakht/fa/payouts/index.md): پول را فقط یک بار به شبا بفرستید، آن را پیگیری کنید و نرسیدن پاسخ را بدون خطر مدیریت کنید.
- [وضعیت‌های پرداخت](https://spirket.github.io/laravel-pardakht/fa/statuses/index.md): نُه وضعیت پرداخت و اقدام شما در هر کدام.
- [مدیریت خطاهای پرداخت در لاراول](https://spirket.github.io/laravel-pardakht/fa/errors/index.md): نوع خطاها، ۳۳ کد پکیج و کد خود درگاه در کنار آن‌ها.
- [وقتی پاسخ درگاه نمی‌رسد](https://spirket.github.io/laravel-pardakht/fa/lost/index.md): وقتی پاسخ درگاه نمی‌رسد، پرداخت را از یک job دوباره تایید کنید.
- [لاگ پرداخت‌ها](https://spirket.github.io/laravel-pardakht/fa/logs/index.md): همه‌ی درخواست‌ها، پاسخ‌ها و callbackها در لاگ، بدون کلید، توکن یا شماره‌ی کامل کارت.
- [ایونت‌های پرداخت و استرداد](https://spirket.github.io/laravel-pardakht/fa/events/index.md): به پرداخت‌های شروع‌شده، انجام‌شده و مستردشده و به خطاها گوش دهید.
- [ذخیره‌ی پرداخت‌ها در دیتابیس](https://spirket.github.io/laravel-pardakht/fa/stored/index.md): پرداخت‌ها و ایونت‌های آن‌ها را برای پشتیبانی و گزارش در دو جدول نگه دارید.
- [تست پرداخت با درگاه fake](https://spirket.github.io/laravel-pardakht/fa/tests/index.md): هنگام توسعه بدون بانک پرداخت بگیرید و در تست، پرداخت را ناموفق کنید.
- [افزودن درگاه پرداخت دلخواه](https://spirket.github.io/laravel-pardakht/fa/custom/index.md): درگاهی را که در پکیج نیست اضافه کنید، با همان قفل، لاگ، ایونت و وضعیت‌ها.
- [تنظیمات Laravel Pardakht](https://spirket.github.io/laravel-pardakht/fa/settings/index.md): متغیرهای محیطی و مقادیر پیش‌فرض Laravel Pardakht برای درگاه‌های پرداخت، بازگشت از درگاه و ذخیرهٔ تراکنش‌ها را ببینید.
- [آماده‌سازی درگاه برای محیط واقعی](https://spirket.github.io/laravel-pardakht/fa/live/index.md): مواردی که پیش از پرداخت مشتریان واقعی با یک درگاه جدید بررسی می‌کنید.
- [مهاجرت از shetabit/payment (multipay) به Laravel Pardakht](https://spirket.github.io/laravel-pardakht/fa/migrate/index.md): برنامه‌ی لاراولی خود را از shetabit/payment یا shetabit/multipay منتقل کنید: تنظیمات هر درگاه، شروع و تایید پرداخت و پرداخت‌های باز.
- [به‌روزرسانی Laravel Pardakht](https://spirket.github.io/laravel-pardakht/fa/upgrade/index.md): برای ارتقای Laravel Pardakht تغییرات مایگریشن‌ها، بازپرداخت و تسویه را به تفکیک نسخه ببینید.
