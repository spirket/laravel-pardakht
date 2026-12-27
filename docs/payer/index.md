# Make sure who paid: national code, mobile number, and allowed cards

Give the order a payer, see which gateway enforces it, and learn from verify whether they are who paid.

A wallet, an exchange, or a lender must know that the money came from the customer's own account. Give the order a `payer`, and fill in what you know of them: the national code, the mobile number, or the cards that may pay:

```go
payment, err := pardakht.Start(ctx, pardakht.Order{
	// ...
	Payer: pardakht.Payer{
		NationalCode: "0012345679",
		Mobile:       "09121234567",
		Cards:        []string{"6037991234561234"},
	},
})
```

```rust
let payment = start(laravel_pardakht::Order {
    // ...
    payer: Payer {
        national_code: "0012345679".into(),
        mobile: "09121234567".into(),
        cards: vec!["6037991234561234".into()],
    },
    ..Default::default()
})
.await?;
```

```php
$payment = Pardakht::start(new PaymentOrder(
    // ...
    payer: new Payer(
        nationalCode: '0012345679',
        mobile: '09121234567',
        cards: ['6037991234561234'],
    ),
));
```

Each gateway gets this in its own fields. The buyer's `customer` is something else: gateways only fill their page with it.

## What each gateway enforces

| Gateway | National code | Mobile | Cards | Card's hash |
| --- | --- | --- | --- | --- |
| `zibal` | ✓ | ✓ | ✓ Any number | — |
| `vandar` | ✓ With mobile | — | ✓ Up to 10 | ✓ |
| `jibit` | With a setting | — | With a setting | Only a yes |
| `pasargad` | With a setting | With a setting | ✓ Only one | ✓ |
| `irankish` | With a setting | — | — | — |
| `zarinpal` | — | — | ✓ Only one | ✓ |
| `nextpay` | — | — | ✓ Only one | — |
| `aqayepardakht` | — | — | ✓ Only one | — |
| `novinopay` | — | — | ✓ Only one | — |
| `payping` | — | — | — | Only a yes |
| `saman` | — | — | — | Only a yes |

The gateways that aren't here have none of this. A gateway that takes only one card isn't told when you allow more, and then verify compares the card itself.

**The card's hash** is the SHA-256 of its number, with which verify compares the allowed cards. **Only a yes** means that an allowed card is certain when the hash is the same, but another hash proves nothing, because the gateway doesn't explain how it makes it.

**With mobile** means that Vandar checks the national code only when the mobile number is there too.

**With a setting** means that the gateway checks it only after it turned that on for your account. Ask for it first, and then write it in `JIBIT_PAYER_CHECKS`, `PASARGAD_PAYER_CHECKS`, or `IRANKISH_PAYER_CHECKS`, such as `national_code,cards`. Without the setting, the package doesn't say that the gateway enforces it.

Ask before you show the gateways, and leave out those that can't make sure of your payer:

```go
for _, gateway := range pardakht.Available(ctx, amount) {
	if len(gateway.Enforces(payer)) > 0 {
		// It makes sure of these parts of the payer.
	}
}
```

```rust
for gateway in available(amount).await? {
    if !gateway.enforces(&payer).is_empty() {
        // It makes sure of these parts of the payer.
    }
}
```

```php
foreach (Pardakht::available($amount) as $gateway) {
    if ($gateway->enforces($payer) !== []) {
        // It makes sure of these parts of the payer.
    }
}
```

## What verify tells

```go
payment, err := pardakht.Verify(ctx, payment, pardakht.Callback(r))
switch payment.PayerMatched {
case pardakht.PayerYes: // the payer is who paid
case pardakht.PayerNo: // another card paid: give the money back
case pardakht.PayerUnknown: // nobody can tell
}
```

```rust
let payment = verify(&payment, Callback::from(&request)).await?;
match payment.payer_matched {
    Some(PayerMatch::Yes) => {}     // the payer is who paid
    Some(PayerMatch::No) => {}      // another card paid: give the money back
    Some(PayerMatch::Unknown) => {} // nobody can tell
    None => {}                      // the order had no payer
}
```

```php
$payment = Pardakht::verify($payment, $request);
match ($payment->payerMatched) {
    PayerMatch::Yes => null,     // the payer is who paid
    PayerMatch::No => null,      // another card paid: give the money back
    PayerMatch::Unknown => null, // nobody can tell
    null => null,                // the order had no payer
};
```

| `payer_matched` | |
| --- | --- |
| `yes` | The gateway made sure of the payer, or the hash of the card is one of the allowed ones |
| `no` | Another card paid |
| `unknown` | The gateway enforces nothing of it, and the hidden card doesn't speak against it |

- **A payment with `no` is still paid.** The money is with you. Don't deliver, and give it back with `reverse` or `refund`.
- **`yes` is about what is in `payer.enforced`.** With `card` or `cards` there, only the card was compared, and not the national code.
- A gateway that finds another person's card before it takes the money fails with `payer_mismatch`, and the payment is `failed`.
- The payment never keeps the national code or a whole card. It has the SHA-256 of the allowed cards with their first and last digits, and from these two someone can find the number. So keep the payment's column private, and never send the whole payment to a browser.

