# Check who paid: national code, mobile number, and allowed cards

Find out whether the money came from the customer's own card, at the gateways that can check it.

A wallet, an exchange, or a lender must know that the money came from the customer's own account. To check this, give the order a `payer` with what you know about the customer: the national code, the mobile number, or the cards that may pay:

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
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Payer;
use Negahi\Pardakht\Order as PaymentOrder;

$payment = Pardakht::start(new PaymentOrder(
    // ...
    payer: new Payer(
        nationalCode: '0012345679',
        mobile: '09121234567',
        cards: ['6037991234561234'],
    ),
));
```

The `customer` of an order is different. A gateway uses it only to fill its page.

## Checks of each gateway

| Gateway | National code | Mobile | Cards | Card hash |
| --- | --- | --- | --- | --- |
| `zibal` | ✓ | ✓ | ✓ Any number of cards | — |
| `vandar` | ✓ With mobile | — | ✓ Up to 10 cards | ✓ |
| `jibit` | With a setting | — | With a setting | Only a yes |
| `pasargad` | With a setting | With a setting | ✓ One card | ✓ |
| `irankish` | With a setting | — | — | — |
| `zarinpal` | — | — | ✓ One card | ✓ |
| `nextpay` | — | — | ✓ One card | — |
| `aqayepardakht` | — | — | ✓ One card | — |
| `novinopay` | — | — | ✓ One card | — |
| `payping` | — | — | — | Only a yes |
| `saman` | — | — | — | Only a yes |

The gateways that aren't in this table check nothing. If a gateway takes only one card and you allow more, the package compares the card itself when you verify.

- **Card hash** is the SHA-256 of the card number, which the package compares with the allowed cards. **Only a yes** means that an equal hash proves the card, but a different hash proves nothing, because the gateway doesn't document how it makes the hash.
- **With mobile** means that Vandar checks the national code only if you also give the mobile number.
- **With a setting** means that the gateway checks this only after it turns the check on for your account. Ask the gateway first. Then set `JIBIT_PAYER_CHECKS`, `PASARGAD_PAYER_CHECKS`, or `IRANKISH_PAYER_CHECKS`, such as `national_code,cards`.

To show only the gateways that can check your payer, ask each one what it enforces:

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

## Reading the result

After you verify the payment, `payer_matched` has the result:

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

| `payer_matched` | Meaning |
| --- | --- |
| `yes` | The gateway checked the payer, or the hash of the card is one of the allowed ones |
| `no` | Another card paid |
| `unknown` | The gateway checks nothing of the payer, and the visible digits of the card don't rule them out |

> [!WARNING]
> A payment with `no` is still paid, and you have the money. Don't deliver the order. Return the money with `reverse` or `refund`.

- `yes` covers only what is in `payer.enforced`. If it has only `card` or `cards`, the national code wasn't checked.
- If a gateway detects another person's card before it takes the money, you get `payer_mismatch`, and the payment is `failed`.
- The payment never keeps the national code or a whole card number. It keeps the SHA-256 of the allowed cards with their first and last digits, from which the number can be calculated. Never send the whole payment to a browser.

