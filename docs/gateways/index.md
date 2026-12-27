# Iranian payment gateways for Laravel: Saman, Zarinpal, Zibal, and 10 more

The 13 gateways, the variables that each one needs, its limits, and what it can do after a payment.

| Name | Variables | Amounts (toman) | Verify within |
| --- | --- | --- | --- |
| `saman` | `SAMAN_TERMINAL_ID` | | 30 minutes |
| `mellat` | `MELLAT_TERMINAL_ID`, `MELLAT_USERNAME`, `MELLAT_PASSWORD` | | |
| `parsian` | `PARSIAN_PIN` | | |
| `sadad` | `SADAD_MERCHANT_ID`, `SADAD_TERMINAL_ID`, `SADAD_KEY` | | |
| `pasargad` | `PASARGAD_USERNAME`, `PASARGAD_PASSWORD`, `PASARGAD_TERMINAL_NUMBER`, `PASARGAD_URL` (optional) | | |
| `irankish` | `IRANKISH_TERMINAL_ID`, `IRANKISH_ACCEPTOR_ID`, `IRANKISH_PASSWORD`, `IRANKISH_PUBLIC_KEY` | | |
| `asanpardakht` | `ASANPARDAKHT_USERNAME`, `ASANPARDAKHT_PASSWORD`, `ASANPARDAKHT_MERCHANT_CONFIG_ID` | | |
| `sepehr` | `SEPEHR_TERMINAL_ID` | | |
| `zarinpal` | `ZARINPAL_MERCHANT_ID`, `ZARINPAL_SANDBOX` | to 100,000,000 | |
| `zibal` | `ZIBAL_MERCHANT` (`zibal` for tests) | 100 to 400,000,000 | |
| `jibit` | `JIBIT_API_KEY`, `JIBIT_SECRET_KEY` | 500 to 200,000,000 | |
| `vandar` | `VANDAR_API_KEY` | from 100 | 20 minutes |
| `payping` | `PAYPING_TOKEN` | | 10 minutes |
| `nextpay` | `NEXTPAY_API_KEY` | | 10 minutes |
| `aqayepardakht` | `AQAYEPARDAKHT_PIN` (`sandbox` for tests) | 1,000 to 400,000,000 | |
| `novinopay` | `NOVINOPAY_MERCHANT_ID` (`test` for tests) | 2,000 to 400,000,000 | 10 minutes |
| `sepal` | `SEPAL_API_KEY`, `SEPAL_SANDBOX` | from 10,000 | |
| `paystar` | `PAYSTAR_GATEWAY_ID`, `PAYSTAR_SIGN_KEY` | 10,000 to 50,000,000 | 10 minutes |
| `bitpay` | `BITPAY_API_KEY` | from 100 | |
| `shepa` | `SHEPA_API_KEY`, `SHEPA_SANDBOX` | | |
| `parspal` | `PARSPAL_API_KEY`, `PARSPAL_SANDBOX` | | |
| `irandargah` | `IRANDARGAH_MERCHANT_ID`, `IRANDARGAH_SANDBOX` | from 1,000 | |
| `payfa` | `PAYFA_API_KEY` | | |
| `sepordeh` | `SEPORDEH_MERCHANT_ID` | | |
| `digipay` | `DIGIPAY_CLIENT_ID`, `DIGIPAY_CLIENT_SECRET`, `DIGIPAY_USERNAME`, `DIGIPAY_PASSWORD`, `DIGIPAY_URL` (optional) | | 3 minutes |
| `torobpay` | `TOROBPAY_CLIENT_ID`, `TOROBPAY_CLIENT_SECRET`, `TOROBPAY_USERNAME`, `TOROBPAY_PASSWORD`, `TOROBPAY_URL` (optional) | 20,000 to 100,000,000 | 10 minutes |
| `snapppay` | `SNAPPPAY_CLIENT_ID`, `SNAPPPAY_CLIENT_SECRET`, `SNAPPPAY_USERNAME`, `SNAPPPAY_PASSWORD`, `SNAPPPAY_URL` (optional) | | |
| `azki` | `AZKI_MERCHANT_ID`, `AZKI_KEY`, `AZKI_URL` (optional) | | |
| `tara` | `TARA_USERNAME`, `TARA_PASSWORD`, `TARA_SERVICE_ID` (optional), `TARA_URL` (optional) | | |
| `bajet` | `BAJET_USERNAME`, `BAJET_PASSWORD`, `BAJET_TERMINAL_ID`, `BAJET_URL` (optional) | | |
| `vibe` | `VIBE_API_KEY` | | |
| `etebarino` | `ETEBARINO_MERCHANT_CODE`, `ETEBARINO_TERMINAL_CODE`, `ETEBARINO_USERNAME`, `ETEBARINO_PASSWORD` | | |

An empty cell means that we know no limit. An amount outside the limits fails with `amount_out_of_range` before anything is sent.

Every gateway has start and verify. The rest depends on the service:

| | Reverse | Refund | Status | Other |
| --- | --- | --- | --- | --- |
| `saman` | 50 minutes | | | |
| `mellat` | Before settle | | | Settle |
| `parsian` | ✓ | | | |
| `sadad` | | | | |
| `pasargad` | ✓ | | | |
| `irankish` | | | | |
| `asanpardakht` | Before settle | | | Settle |
| `sepehr` | | | | |
| `zarinpal` | 30 minutes | | ✓ | |
| `zibal` | | | ✓ | |
| `jibit` | Some accounts | Whole or part | ✓ | |
| `vandar` | | | ✓ | |
| `payping` | 30 minutes | | | |
| `nextpay` | 20 minutes | | | |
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
| `digipay` | | Whole or part | | Deliver |
| `torobpay` | | Whole | ✓ | Settle, update, eligibility |
| `snapppay` | Before settle | Whole | ✓ | Settle, update, eligibility |
| `azki` | ✓ | | ✓ | |
| `tara` | | | | |
| `bajet` | | | ✓ | |
| `vibe` | | | | |
| `etebarino` | | | | |

Anything else fails with `unsupported`, and nothing is sent. PayPing reverses only a payment that started with `isReversible` in the order's `extra`.

Saman needs three things to know:

- Give Saman the IP of your server, or no payment starts.
- The customer goes there with a form that the browser posts, so use the package's redirect. The payment page opens only when the browser tells which site it came from, so don't send `Referrer-Policy: no-referrer`.
- Saman knows a payment by the receipt in the callback. When the customer never comes back there is no receipt, so verify fails with `in_progress`, and Saman gives the money back after 30 minutes. The package refuses a receipt that came for another payment in the last day. It keeps this in the cache, so use one that all your servers share.

A terminal that has BluPay needs no setting: the payment goes to the address that Saman answers.

Most of the other banks also need the IP of your server, and these are good to know:

- **Mellat and AsanPardakht** give `verified` after verify, and give the money back when nobody settles. Call settle every time, as in the example.
- **Bank order numbers.** Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, and Etebarino take only numbers. The package sends your id when it is a number of up to 15 digits, and otherwise makes 15 digits from it, always the same ones. `pardakht.Number(id)` in Go tells them.
- **IranKish** gives a public key. Put the PEM on one line in `.env`, in quotes and with `\n` for the ends of its lines.
- **Sepehr** listens on port 8081, so your server's firewall must let it out.

## Where each gateway comes from

| | |
| --- | --- |
| Its own documentation | Saman, Zarinpal, Zibal, Jibit, Vandar, PayPing, NextPay, Aqaye Pardakht, NovinoPay, Sepal, PayStar, Digipay, and TorobPay |
| The code of other open packages that work with it | Mellat, Parsian, Sadad, Pasargad, IranKish, AsanPardakht, Sepehr, BitPay, Shepa, ParsPal, IranDargah, Payfa, Sepordeh, SnappPay, Azki Vam, Tara, Bajet, Vibe, and Etebarino |

The second group gives its documentation only to its merchants. Test these more carefully: a detail may have changed, or a code may be missing and come as `unknown_error`. If you have the documentation or find a difference, please [open an issue](https://github.com/spirket/laravel-pardakht/issues).

**Not here yet:** Lendo and Digify, because we couldn't find enough about their services. IDPay and Pay.ir are left out, because the other packages removed them.

