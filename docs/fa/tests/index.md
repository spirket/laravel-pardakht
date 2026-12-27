# درگاه fake برای توسعه و تست

درگاه fake بدون بانک پرداخت می‌کند و هر وقت بخواهید با یک کد خطا می‌دهد.

درگاه `fake` بدون بانک پرداخت می‌کند. مشتری مستقیم برمی‌گردد و پرداخت `paid` می‌شود، و اگر سفارش پرداخت‌کننده داشته باشد به اسم او. در محیط production کار نمی‌کند.


| | |
| --- | --- |
| **Go** | `fake.New()`, `github.com/spirket/laravel-pardakht/fake` |
| **Rust** | `gateways::Fake::default()` |
| **PHP** | `PARDAKHT_FAKE=true` |


برای دیدن رفتار برنامه با خطا، یک کد به آن بدهید تا هر تأیید با همان کد شکست بخورد:


| | |
| --- | --- |
| **Go** | `&fake.Gateway{Fails: pardakht.UnknownResult}` |
| **Rust** | `Fake { fails: Some(Code::UnknownResult), ..Default::default() }` |
| **PHP** | `config(['pardakht.gateways.fake.fails' => Code::UnknownResult])` |


درخواست‌ها از HTTP client خود لاراول می‌روند، پس fake آن هم کار می‌کند.

