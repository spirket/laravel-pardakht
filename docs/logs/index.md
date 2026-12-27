# Logs of every request to a gateway

Every request and answer, without keys, tokens, or whole card numbers.

Every callback, request, and operation is one line, with the fields apart:

```text
INFO  pardakht: callback       payment_id=01JG... gateway=digipay operation=verify callback={trackingCode: 772001, type: 13}
INFO  pardakht: request        method=POST url=https://api.mydigipay.com/.../purchases/verify http_status=200 duration_ms=412
ERROR pardakht: verify failed  payment_id=01JG... gateway=digipay amount=2500000 status=unknown error=unknown_result bank_code=9011
```

- `unknown` is an error, a problem with your account or request is a warning, and a customer who didn't pay is only information.
- `PARDAKHT_LOG_BODIES=true` adds what is sent and received.
- Keys, tokens, passwords, addresses, and names are never in the log. Cards and mobile numbers keep only their first and last digits.
- In PHP, `PARDAKHT_LOG_CHANNEL` sends the lines to a channel of their own.

