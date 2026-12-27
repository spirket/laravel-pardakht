# خرید اقساطی با دیجی‌پی، ترب‌پی، اسنپ‌پی و ۵ سرویس دیگر

سرویس اعتباری هم یک درگاه است که فقط اطلاعات بیشتری از سفارش می‌خواهد.

سرویس اعتباری هم درگاهی مثل بقیه است و فقط اطلاعات بیشتری از سفارش می‌خواهد. جمع کالاها، مالیات و ارسال، منهای تخفیف، باید برابر مبلغ باشد. پکیج این را قبل از فرستادن درخواست بررسی می‌کند.

## سفارش


```go
pardakht.Order{
	ID:          rand.Text(),
	Amount:      pardakht.Toman(275_000), // 2 × 120,000 + 50,000 shipping - 15,000 discount
	CallbackURL: back,
	Gateway:     "torobpay",
	Customer: pardakht.Customer{
		Name: "سارا احمدی", Mobile: "09121234567",
		Province: "تهران", City: "تهران", Address: "خیابان ولیعصر، پلاک ۱", PostalCode: "1234567890",
	},
	Items: []pardakht.Item{
		{ID: "p1", Name: "کفش", Category: "پوشاک", Brand: "نایکی", Price: pardakht.Toman(120_000), Count: 2},
	},
	Shipping: pardakht.Toman(50_000),
	Discount: pardakht.Toman(15_000),
}
```

```rust
laravel_pardakht::Order {
    id: Uuid::now_v7().to_string(),
    amount: Money::toman(275_000), // 2 × 120,000 + 50,000 shipping - 15,000 discount
    callback_url: back,
    gateway: "torobpay".into(),
    customer: Customer {
        name: "سارا احمدی".into(),
        mobile: "09121234567".into(),
        province: "تهران".into(),
        city: "تهران".into(),
        address: "خیابان ولیعصر، پلاک ۱".into(),
        postal_code: "1234567890".into(),
        ..Default::default()
    },
    items: vec![Item {
        id: "p1".into(),
        name: "کفش".into(),
        category: "پوشاک".into(),
        brand: "نایکی".into(),
        price: Money::toman(120_000),
        count: 2,
        ..Default::default()
    }],
    shipping: Money::toman(50_000),
    discount: Money::toman(15_000),
    ..Default::default()
}
```

```php
new PaymentOrder(
    id: (string) Str::ulid(),
    amount: Money::toman(275_000), // 2 × 120,000 + 50,000 shipping - 15,000 discount
    callbackUrl: $back,
    gateway: 'torobpay',
    customer: new Customer(
        name: 'سارا احمدی', mobile: '09121234567',
        province: 'تهران', city: 'تهران', address: 'خیابان ولیعصر، پلاک ۱', postalCode: '1234567890',
    ),
    items: [
        new Item('p1', 'کفش', Money::toman(120_000), 2, category: 'پوشاک', brand: 'نایکی'),
    ],
    shipping: Money::toman(50_000),
    discount: Money::toman(15_000),
);
```


## هر سرویس چه می‌خواهد

- **ترب‌پی** کالاها و همه‌ی مشخصات مشتری به‌جز ایمیل را می‌خواهد.
- **اسنپ‌پی** کالاها و شماره‌ی موبایل را می‌خواهد. شناسه‌ی سفارش باید ۵ تا ۱۰ رقم باشد یا یک حرف داشته باشد.
- **ازکی‌وام** و **تارا** کالاها و شماره‌ی موبایل را می‌خواهند. تارا آی‌پی مشتری را هم می‌خواهد که در `extra` سفارش با اسم `ip` می‌رود.
- **وایب** و **اعتبارینو** کالاها را می‌خواهند. در اعتبارینو، `category` هر کالا همان گروه کالایی است که به فروشگاه شما داده است.
- **باجت** می‌تواند `nationalId` مشتری و `basketItems` را در `extra` بگیرد.
- **دیجی‌پی** فقط شماره‌ی موبایل را می‌خواهد، و برای خرید اقساطی کالاها را هم. هر کالا می‌تواند `kind` داشته باشد که دیجی‌پی از آن استفاده می‌کند: بادوام، مصرفی، خدمات یا نیمه‌بادوام.

## بعد از پرداخت

- **ترب‌پی و اسنپ‌پی** بعد از تأیید وضعیت `verified` می‌دهند و تسویه آن را `paid` می‌کند. ترب‌پی بعد از ۱۰ دقیقه خودش تسویه می‌کند.
- **اسنپ‌پی** لغو (reverse) را قبل از تسویه و برگشت پول (refund) را بعد از آن دارد. برای برگشت بخشی از پول، کالاهای باقی‌مانده را با update بفرستید.
- **دیجی‌پی** برای خرید اعتباری لازم دارد که وقتی کالا به مشتری رسید deliver را صدا بزنید. خریدی که تا ۳ دقیقه تأیید نشود به مشتری برمی‌گردد.

