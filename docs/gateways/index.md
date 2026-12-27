# Iranian payment gateways for Laravel: Saman, Zarinpal, Zibal, and 29 more

The 32 gateways, the variables that each one needs, its limits, and what it can do after a payment.

Every gateway takes a payment (`start`) and confirms it (`verify`). The table shows what else you can do with each one:

- **Cancel a payment (`reverse`)** gives the customer all of the money back soon after the payment, for example when the goods are gone.
- **Give money back (`refund`)** works later too, for all or a part of the money, for example when the customer returns something.
- **Ask about a payment (`status`)** tells whether it was paid, and changes nothing. Use it when an answer got lost.

In the table:

- **✓** you can do it with the package. The text beside it is the gateway's limit.
- **Not in the package** the gateway has it, but you do it in the gateway's panel or with its own API. Its documentation isn't public, it needs what a payment doesn't have, or we haven't added it yet.
- **—** the gateway's own documentation doesn't have it.
- **?** we didn't find the gateway's full documentation, so it may have this. Ask the gateway.

| Gateway | Cancel a payment | Give money back | Ask about a payment | More |
| --- | --- | --- | --- | --- |
| **Banks** | | | | |
| `saman` | ✓ Up to 50 minutes | — | — | — |
| `mellat` | ✓ Before settle, up to 3 hours | ✓ All or a part, after settle | ✓ | ✓ Settle |
| `parsian` | ✓ | Not in the package | ? | ? |
| `sadad` | ? | Not in the package | ? | ? |
| `pasargad` | ✓ Before verify | Not in the package | ✓ | — |
| `irankish` | ✓ Only the same day | — | ✓ | — |
| `asanpardakht` | ✓ Before settle | — | — | ✓ Settle |
| `sepehr` | ✓ | ? | ? | ? |
| **Facilitators** | | | | |
| `zarinpal` | ✓ Up to 30 minutes | ✓ All or a part | ✓ | — |
| `zibal` | — | ✓ All or a part | ✓ | — |
| `jibit` | ✓ Only for some accounts | ✓ All or a part | ✓ | ✓ Inquiries, payouts |
| `vandar` | — | ✓ All or a part | ✓ | ✓ Inquiries, payouts |
| `payping` | ✓ Up to 30 minutes | — | ✓ | — |
| `nextpay` | ✓ Up to 20 minutes | — | — | ✓ Inquiries, payouts |
| `aqayepardakht` | — | — | ✓ | ✓ Payouts |
| `novinopay` | — | — | — | — |
| `sepal` | — | — | ✓ | — |
| `paystar` | — | — | ✓ | — |
| `bitpay` | ? | ? | ? | ? |
| `shepa` | — | ✓ All or a part | — | — |
| `parspal` | — | — | ✓ | — |
| `irandargah` | — | Not in the package | ✓ | — |
| `payfa` | ? | ? | ? | ? |
| `sepordeh` | — | — | ✓ Up to 24 hours | — |
| **Buy now, pay later (BNPL)** | | | | |
| `digipay` | — | ✓ All or a part | — | ✓ Deliver |
| `torobpay` | — | ✓ Only all of it | ✓ | ✓ Settle, update, eligibility |
| `snapppay` | ✓ Before settle | ✓ Only all of it | ✓ | ✓ Settle, update, eligibility |
| `azki` | ✓ | ? | ✓ | ? |
| `tara` | ? | ? | ? | ? |
| `bajet` | ? | ? | ✓ | ? |
| `vibe` | ? | ? | ? | ? |
| `etebarino` | ? | ? | ? | ? |

The words under **More** mean:

- **settle** finishes a payment after verify. Without it, the money can go back to the customer.
- **deliver** tells the service that the customer has the goods.
- **update** lowers the amount after the purchase, for example when the customer returns one of the items.
- **eligibility** tells whether the customer can buy this amount in installments.
- **[inquiries](../inquiries/index.md)** tell whose a card, an IBAN, or a mobile number is.
- **[payouts](../payouts/index.md)** send money from your account to an IBAN.

A call that has no ✓ here fails with `unsupported`, and nothing is sent.

Some of them have conditions:

- **Pasargad** takes a payment back only until verify, which confirms it at once. After that it has a refund, which needs the customer's whole card number, and no payment has that.
- **Mellat** refunds only a payment that you settled, from the credit that your shop has there; without enough of it, the error is `insufficient_balance`. It may be off for your terminal, so ask Behpardakht for it. A payment can have several refunds, up to its amount. The id of a refund must not be the id of an order too. Mellat finds a refund only by the number of its answer: when that answer was lost the refund stays `unknown`, and a person must look in Mellat's panel before anyone sends it again. `RefundStatus` follows an older guide of the bank, from 2010.
- **Sadad and Parsian** have a refund, as a separate service with its own account. For Sadad, the two open packages that call it use different addresses and signatures, and for Parsian there is only one package. We don't guess with money, so these wait for their documentation.
- **IranKish** also finds a payment whose customer never came back. When its status is `pending`, the customer paid and you didn't verify: call verify with the payment that the status returned, without a callback. A payment that nobody paid is an error, such as `in_progress`.
- **IranKish and Sepehr** reverse only for a terminal that may do it. Ask your bank for it. IranKish does it until 23:45 of the same day.
- **AsanPardakht** reverses until you settle, and settles by itself 3 hours after the payment.
- **Zarinpal** needs `ZARINPAL_ACCESS_TOKEN` and `ZARINPAL_TERMINAL_ID` for a refund, and its sandbox has none. It follows Zarinpal's own SDKs, because its documentation has no page about refunds now. It can't tell later where a refund is, so `RefundStatus` fails with `unsupported`. If a refund is `unknown`, look in Zarinpal's panel before you send it again.
- **Zibal** refunds from your company's bank account that is connected to it, and needs `ZIBAL_ACCESS_TOKEN` and `ZIBAL_ACCOUNT_ID`. A whole payment goes back at once when its bank still can.
- **Shepa** refunds from the balance of its refund service, which you ask it to turn on. It can't tell later where a refund is, so `RefundStatus` fails with `unsupported`.
- **IranDargah** has a refund, but its documentation gives only the address and not the fields.
- **PayPing** explains only the status of a paid payment, and the others come as `unknown_error` with its number. It reverses only a payment that started with `isReversible` in the order's `extra`.
- **Vandar** refunds only the payments that went through Saman or Behpardakht.
- **Aqaye Pardakht** needs `AQAYEPARDAKHT_ACCOUNT` and `AQAYEPARDAKHT_CODE` for the status. It tells only that the customer paid, and not whether you verified, so the payment stays `pending` until you verify it. A payment that isn't paid is the error `in_progress`.

## Banks

| Name | Amounts (toman) | Verify within |
| --- | --- | --- |
| `saman` | | 30 minutes |
| `mellat` | | |
| `parsian` | | |
| `sadad` | | |
| `pasargad` | | 10 minutes |
| `irankish` | | |
| `asanpardakht` | | 30 minutes |
| `sepehr` | | |

An empty cell means that we know no limit. An amount outside the limits fails with `amount_out_of_range` before anything is sent.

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

Saman needs three things to know:

- Give Saman the IP of your server, or no payment starts.
- The customer goes there with a form that the browser posts, so use the package's redirect, or [send the form yourself](../pay/#spa). The payment page opens only when the browser tells which site it came from, so don't send `Referrer-Policy: no-referrer`.
- Saman knows a payment by the receipt in the callback. When the customer never comes back there is no receipt, so verify fails with `in_progress`, and Saman gives the money back after 30 minutes. The package refuses a receipt that came for another payment in the last day. It keeps this in the cache, so use one that all your servers share.

A terminal that has BluPay needs no setting: the payment goes to the address that Saman answers.

Most of the other banks also need the IP of your server, and these are good to know:

- **Mellat and AsanPardakht** give `verified` after verify, and give the money back when nobody settles. Call settle every time, as in the example.
- **Bank order numbers.** Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, and Etebarino take only numbers. The package sends your id when it is a number of up to 15 digits, and otherwise makes 15 digits from it, always the same ones. `pardakht.Number(id)` in Go tells them.
- **IranKish** gives a public key. Put the PEM on one line in `.env`, in quotes and with `\n` for the ends of its lines.
- **Sepehr** listens on port 8081, so your server's firewall must let it out.

## Facilitators

| Name | Amounts (toman) | Verify within |
| --- | --- | --- |
| `zarinpal` | to 100,000,000 | |
| `zibal` | 100 to 400,000,000 | |
| `jibit` | 500 to 200,000,000 | |
| `vandar` | from 100 | 20 minutes |
| `payping` | | 10 minutes |
| `nextpay` | | 10 minutes |
| `aqayepardakht` | 1,000 to 400,000,000 | |
| `novinopay` | 2,000 to 400,000,000 | 10 minutes |
| `sepal` | from 10,000 | |
| `paystar` | 10,000 to 50,000,000 | 10 minutes |
| `bitpay` | from 100 | |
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

**Vandar's refresh token** is what refunds, inquiries, and payouts work with, and it needs care:

- Take the first one from Vandar's panel. Vandar replaces it at each use, so after the first time the newest one is only in the cache. Use a cache that keeps its data and that all your servers share, such as Redis.
- It ends after 10 days without a use. Ask for the [balance](../payouts/index.md) once a day from the scheduler, and it never does.
- If the cache is lost, put a new token from the panel in `.env`.

A refund at Vandar leaves your wallet, and its answer can't be asked again when it is lost. The refund is then `unknown`, and a person must look in Vandar's panel before anyone sends it again.

## Credit services

| Name | Amounts (toman) | Verify within |
| --- | --- | --- |
| `digipay` | | 3 minutes |
| `torobpay` | 20,000 to 100,000,000 | 10 minutes |
| `snapppay` | | |
| `azki` | | |
| `tara` | | |
| `bajet` | | |
| `vibe` | | |
| `etebarino` | | |

Copy the lines of your gateway to `.env`:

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

What each of them wants to know about the order is in [Buy now, pay later](../bnpl/index.md).

## Where each gateway comes from

| | |
| --- | --- |
| Its own documentation | Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, PayStar, Shepa, ParsPal, IranDargah, Sepordeh, Pasargad, IranKish, AsanPardakht, Digipay, TorobPay, and Mellat |
| The code of other open packages that work with it | Parsian, Sadad, Sepehr, BitPay, Payfa, SnappPay, Azki Vam, Tara, Bajet, Vibe, and Etebarino |

Mellat follows the guide of Behpardakht itself, version 1.29 from 2023, which another open project keeps. The status of a payment at IranKish follows three open packages, which agree. We found no full documentation of the second group: most of them give it only to their merchants. A code that they don't have comes as `unknown_error`. If you have the documentation or find a difference, please [open an issue](https://github.com/spirket/laravel-pardakht/issues).

IDPay and Pay.ir are left out, because the other packages removed them.

