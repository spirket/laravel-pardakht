# Iranian payment gateways for Laravel: Saman, Zarinpal, Zibal, and 10 more

The 13 gateways, the variables that each one needs, its limits, and what it can do after a payment.

| Name | Variables | Amounts (toman) | Verify within |
| --- | --- | --- | --- |
| `saman` | `SAMAN_TERMINAL_ID` | | 30 minutes |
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
| `digipay` | `DIGIPAY_CLIENT_ID`, `DIGIPAY_CLIENT_SECRET`, `DIGIPAY_USERNAME`, `DIGIPAY_PASSWORD`, `DIGIPAY_URL` (optional) | | 3 minutes |
| `torobpay` | `TOROBPAY_CLIENT_ID`, `TOROBPAY_CLIENT_SECRET`, `TOROBPAY_USERNAME`, `TOROBPAY_PASSWORD`, `TOROBPAY_URL` (optional) | 20,000 to 100,000,000 | 10 minutes |

An empty cell means that the documentation doesn't tell. An amount outside the limits fails with `amount_out_of_range` before anything is sent.

Every gateway has start and verify. The rest depends on the service:

| | Reverse | Refund | Status | Other |
| --- | --- | --- | --- | --- |
| `saman` | 50 minutes | | | |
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
| `digipay` | | Whole or part | | Deliver |
| `torobpay` | | Whole | ✓ | Settle, update, eligibility |

Anything else fails with `unsupported`, and nothing is sent. PayPing reverses only a payment that started with `isReversible` in the order's `extra`.

Saman needs three things to know:

- Give Saman the IP of your server, or no payment starts.
- The customer goes there with a form that the browser posts, so use the package's redirect. The payment page opens only when the browser tells which site it came from, so don't send `Referrer-Policy: no-referrer`.
- Saman knows a payment by the receipt in the callback. When the customer never comes back there is no receipt, so verify fails with `in_progress`, and Saman gives the money back after 30 minutes. The package refuses a receipt that came for another payment in the last day. It keeps this in the cache, so use one that all your servers share.

A terminal that has BluPay needs no setting: the payment goes to the address that Saman answers.

**Not here yet:** SnappPay, Azki Vam, Tara, Lendo, Behpardakht (Mellat), Sadad (Melli), Parsian, Pasargad, IranKish, AsanPardakht, and Sepehr. We add a gateway only from its own documentation, and theirs isn't public or we couldn't open it. If you have it, please [open an issue](https://github.com/spirket/laravel-pardakht/issues).

