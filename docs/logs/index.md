# Payment logs

Every request, answer, and callback in the log, without keys, tokens, or whole card numbers.

Every callback, request, and operation is one line in the log, with separate fields:

```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```

- An `unknown` result is logged as an error, a problem with your account or your request as a warning, and a customer who didn't pay as information.
- To add the content of requests and answers, set `PARDAKHT_LOG_BODIES=true`.
- Keys, tokens, passwords, addresses, and names are never in the log. Cards and mobile numbers keep only their first and last digits.
- In PHP, you may send these lines to a separate channel with `PARDAKHT_LOG_CHANNEL`.

