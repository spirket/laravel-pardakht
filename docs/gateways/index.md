# Iranian payment gateways for Laravel: Saman, Zarinpal, Zibal, and 29 more

The 32 supported gateways, what each one can do, its limits, and the variables that it needs.

## Supported features

Every gateway can start and verify a payment. This table shows what else you can do with each one:

| Gateway | Reverse | Refund | Status | More |
| --- | --- | --- | --- | --- |
| **Banks** | | | | |
| `saman` | ✓ Up to 50 minutes | — | — | — |
| `mellat` | ✓ Before settle, up to 3 hours | ✓ Full or partial, after settle | ✓ | ✓ Settle |
| `parsian` | ✓ | Not in the package | ? | ? |
| `sadad` | ? | Not in the package | ? | ? |
| `pasargad` | ✓ Before verify | Not in the package | ✓ | — |
| `irankish` | ✓ Same day only | — | ✓ | — |
| `asanpardakht` | ✓ Before settle | — | — | ✓ Settle |
| `sepehr` | ✓ | ? | ? | ? |
| **Facilitators** | | | | |
| `zarinpal` | ✓ Up to 30 minutes | ✓ Full or partial | ✓ | — |
| `zibal` | — | ✓ Full or partial | ✓ | — |
| `jibit` | ✓ Some accounts only | ✓ Full or partial | ✓ | ✓ Inquiries, payouts |
| `vandar` | — | ✓ Full or partial | ✓ | ✓ Inquiries, payouts |
| `payping` | ✓ Up to 30 minutes | — | ✓ | — |
| `nextpay` | ✓ Up to 20 minutes | — | — | ✓ Inquiries, payouts |
| `aqayepardakht` | — | — | ✓ | ✓ Payouts |
| `novinopay` | — | — | — | — |
| `sepal` | — | — | ✓ | — |
| `paystar` | — | — | ✓ | — |
| `bitpay` | ? | ? | ? | ? |
| `shepa` | — | ✓ Full or partial | — | — |
| `parspal` | — | — | ✓ | — |
| `irandargah` | — | Not in the package | ✓ | — |
| `payfa` | ? | ? | ? | ? |
| `sepordeh` | — | — | ✓ Up to 24 hours | — |
| **Buy now, pay later (BNPL)** | | | | |
| `digipay` | — | ✓ Full or partial | — | ✓ Deliver |
| `torobpay` | — | ✓ Full only | ✓ | ✓ Settle, update, eligibility |
| `snapppay` | ✓ Before settle | ✓ Full only | ✓ | ✓ Settle, update, eligibility |
| `azki` | ✓ | ? | ✓ | ? |
| `tara` | ? | ? | ? | ? |
| `bajet` | ? | ? | ✓ | ? |
| `vibe` | ? | ? | ? | ? |
| `etebarino` | ? | ? | ? | ? |

- **✓** means that the package supports it. The text beside it is the gateway's limit.
- **Not in the package** means that the gateway has this feature, but you must use its panel or its own API.
- **—** means that the gateway's documentation doesn't have this feature.
- **?** means that the gateway's full documentation isn't public, so ask the gateway.

The columns are these actions:

- **Reverse** cancels a whole payment soon after it, for example when the goods are out of stock.
- **Refund** returns all or a part of the money later, for example when the customer returns an item.
- **Status** asks whether a payment was paid, and changes nothing.
- **Settle** finishes a payment after you verify it. Without it, the money can go back to the customer.
- **Deliver** tells a credit service that the customer has the goods.
- **Update** lowers the amount of a credit purchase after a return.
- **Eligibility** asks whether the customer can buy this amount in installments.
- **[Inquiries](../inquiries/index.md)** check who owns a card, an IBAN, or a mobile number, and **[payouts](../payouts/index.md)** send money to an IBAN.

An action without ✓ fails with `unsupported`, and nothing is sent.

## Conditions of each gateway

- **Pasargad** can reverse a payment only before you verify it. After that it needs the customer's whole card number for a refund, which no payment has.
- **Mellat** refunds only a settled payment, from your shop's credit there. Without enough credit, you get `insufficient_balance`. Ask Behpardakht to turn refunds on for your terminal. A payment can have several refunds, up to its amount. The ID of a refund must be different from the ID of every order.
- **Sadad and Parsian** offer refunds as a separate service whose documentation isn't public, so the package doesn't call it.
- **IranKish** can find a payment whose customer never came back. If its status is `pending`, the customer paid and you must verify it: call verify with the payment that the status returned, without a callback. A payment that nobody paid gives an error, such as `in_progress`.
- **IranKish and Sepehr** reverse a payment only if your bank has allowed it for your terminal. IranKish does it until 23:45 of the same day.
- **AsanPardakht** can reverse a payment until you settle it. It settles by itself 3 hours after the payment.
- **Zarinpal** needs `ZARINPAL_ACCESS_TOKEN` and `ZARINPAL_TERMINAL_ID` for a refund, and has no refunds in its sandbox. It can't report the status of a refund, so `RefundStatus` fails with `unsupported`.
- **Zibal** refunds from the company bank account that is connected to it, and needs `ZIBAL_ACCESS_TOKEN` and `ZIBAL_ACCOUNT_ID`. If the bank still allows it, a whole payment is returned at once.
- **Shepa** refunds from the balance of its refund service, which you must ask it to turn on. It can't report the status of a refund, so `RefundStatus` fails with `unsupported`.
- **IranDargah** has refunds, but doesn't document the fields of the request.
- **PayPing** documents only the status of a paid payment. The others give `unknown_error` with its number. It reverses only a payment that you started with `isReversible` in the order's `extra`.
- **Vandar** refunds from your wallet there, and only the payments that went through Saman or Behpardakht.
- **Aqaye Pardakht** needs `AQAYEPARDAKHT_ACCOUNT` and `AQAYEPARDAKHT_CODE` for the status. It reports that the customer paid, but not whether you verified the payment, so the payment stays `pending` until you verify it. An unpaid payment gives `in_progress`.

> [!WARNING]
> Mellat, Zarinpal, and Vandar can't find a refund whose answer was lost, and the refund stays `unknown`. Check the gateway's panel before you send it again, or the customer may get the money twice.

## Banks

| Gateway | Amount (toman) | Verify within |
| --- | --- | --- |
| `saman` | | 30 minutes |
| `mellat` | | |
| `parsian` | | |
| `sadad` | | |
| `pasargad` | | 10 minutes |
| `irankish` | | |
| `asanpardakht` | | 30 minutes |
| `sepehr` | | |

An empty cell means that the gateway documents no limit. An amount outside the limits fails with `amount_out_of_range` before anything is sent.

Copy the lines of your gateway to `.env`:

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

**Saman** has these requirements:

- Register your server's IP address with Saman. Otherwise, no payment starts.
- The browser must post a form to Saman, so use the package's redirect or [submit the form yourself](../pay/#spa). Saman checks which site the customer came from, so don't send the `Referrer-Policy: no-referrer` header.
- Saman identifies a payment by the receipt in the callback. If the customer never comes back, verify fails with `in_progress`, and Saman returns the money after 30 minutes.
- To refuse a receipt that was used for another payment, the package keeps each receipt in the cache for a day. Use a cache that all your servers share.
- A terminal with BluPay needs no other setting.

Most of the other banks also need your server's IP address. In addition:

- **Mellat and AsanPardakht** return `verified` after verify, and return the money to the customer if you don't settle. Call settle every time, as in the example.
- **Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, and Etebarino** accept only a number as the order ID. If your ID is a number of up to 15 digits, the package sends it as it is. Otherwise, it makes a 15-digit number from your ID, and the result is always the same. In Go, `pardakht.Number(id)` returns this number.
- **IranKish** gives you a public key. Write the PEM on one line in `.env`, in quotes, with `\n` at the end of each line.
- **Sepehr** uses port 8081, so your firewall must allow outgoing connections to it.

## Payment facilitators

| Gateway | Amount (toman) | Verify within |
| --- | --- | --- |
| `zarinpal` | Up to 100,000,000 | |
| `zibal` | 100 to 400,000,000 | |
| `jibit` | 500 to 200,000,000 | |
| `vandar` | From 100 | 20 minutes |
| `payping` | | 10 minutes |
| `nextpay` | | 10 minutes |
| `aqayepardakht` | 1,000 to 400,000,000 | |
| `novinopay` | 2,000 to 400,000,000 | 10 minutes |
| `sepal` | From 10,000 | |
| `paystar` | 10,000 to 50,000,000 | 10 minutes |
| `bitpay` | From 100 | |
| `shepa` | | 15 minutes |
| `parspal` | | |
| `irandargah` | 10,000 to 400,000,000 | |
| `payfa` | | |
| `sepordeh` | | |

Copy the lines of your gateway to `.env`:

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

**Vandar's refresh token** is needed for refunds, inquiries, and payouts:

- Copy the first token from Vandar's panel to `.env`. Vandar replaces the token each time it is used, and the package keeps the newest one in the cache. Use a persistent cache that all your servers share, such as Redis.
- The token expires after 10 days without use. To keep it, ask for the [balance](../payouts/#status) once a day from the scheduler.
- If you lose the cache, copy a new token from the panel to `.env`.

## Credit services

| Service | Amount (toman) | Verify within |
| --- | --- | --- |
| `digipay` | | 3 minutes |
| `torobpay` | 20,000 to 100,000,000 | 10 minutes |
| `snapppay` | | |
| `azki` | | |
| `tara` | | |
| `bajet` | | |
| `vibe` | | |
| `etebarino` | | |

Copy the lines of your service to `.env`:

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

These services need more information about the order. See [Buy now, pay later](../bnpl/index.md).

## Sources

Each gateway in this package follows one of these sources:

| Source | Gateways |
| --- | --- |
| The gateway's own documentation | Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, PayStar, Shepa, ParsPal, IranDargah, Sepordeh, Pasargad, IranKish, AsanPardakht, Digipay, TorobPay, and Mellat |
| The code of other open packages that work with it | Parsian, Sadad, Sepehr, BitPay, Payfa, SnappPay, Azki Vam, Tara, Bajet, Vibe, and Etebarino |

Mellat follows version 1.29 of Behpardakht's own guide, from 2023, and its `RefundStatus` follows an older guide from 2010. The payment status of IranKish and the refund of Zarinpal follow open packages and SDKs, because the public documentation doesn't have them.

The gateways in the second row give their full documentation only to merchants. If one of them returns a code that the package doesn't know, you get `unknown_error`. If you have the documentation or find a difference, please [open an issue](https://github.com/spirket/laravel-pardakht/issues).

IDPay and Pay.ir aren't supported.

