# The statuses of a payment

The nine statuses, and what to do at each one.

| | | What to do |
| --- | --- | --- |
| `pending` | The customer hasn't come back | Wait, or verify from a job |
| `verified` | The money is certain, and settle is left | Settle |
| `paid` | Done | Deliver the order |
| `canceled` | The customer left | Offer another try |
| `failed` | Not paid | Offer another try |
| `unknown` | The answer was lost | Say neither yes nor no, and [verify again](../lost/index.md) |
| `reversed` | Undone | |
| `refund_pending` | The gateway took the refund | Ask for its status later |
| `refunded` | The money went back | |

`payment.Paid()`, `payment.paid()`, and `$payment->paid()` are true for `verified` and `paid`.

