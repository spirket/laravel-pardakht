# Buy now, pay later with Digipay, TorobPay, SnappPay, and 5 more

Take payments in installments through a credit service, with the items and the customer of the order.

A credit service works like any other gateway, but needs more information about the order.

## Creating the order

Give the order its items and the customer. The items, tax, and shipping, less the discount, must add up to the amount. The package checks this before it sends anything:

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

## Required fields

- **TorobPay** needs the items and every field of the customer except the email.
- **SnappPay** needs the items and the mobile number. The order ID must have 5 to 10 digits, or contain a letter.
- **Azki Vam** needs the items and the mobile number.
- **Tara** needs the items, the mobile number, and the customer's IP address, as `ip` in the order's `extra`.
- **Vibe** and **Etebarino** need the items. For Etebarino, the `category` of an item is the product group that it gave your shop.
- **Bajet** accepts the customer's `nationalId` and the `basketItems` in `extra`.
- **Digipay** needs the mobile number, and also the items for buy now, pay later. An item may have a `kind`: durable, semi-durable, consumable, or service.

## Finishing the purchase

- **TorobPay and SnappPay** return `verified` after verify, and settle makes the payment `paid`. TorobPay settles by itself after 10 minutes.
- **SnappPay** has reverse before you settle, and refund after it. To return a part of the money, call update with the items that are left.
- **Digipay** needs a deliver call when the customer gets the goods of a credit purchase. If you don't verify a purchase within 3 minutes, the money goes back to the customer.

