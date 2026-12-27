# Payment statuses

The nine statuses of a payment, and what to do for each one.

A payment has one of these statuses:

| Status | Meaning | What to do |
| --- | --- | --- |
| `pending` | The customer hasn't come back yet | Wait, or verify from a job |
| `verified` | The payment is verified, but not settled | Settle it |
| `paid` | The payment is complete | Deliver the order |
| `canceled` | The customer canceled | Offer another try |
| `failed` | The customer didn't pay | Offer another try |
| `unknown` | The gateway's answer was lost | Tell the customer that you are checking, and [verify again](../lost/index.md) |
| `reversed` | The payment was reversed | Nothing |
| `refund_pending` | The gateway accepted the refund | Ask for the refund's status later |
| `refunded` | The money went back to the customer | Nothing |

To check whether the money arrived, call `payment.Paid()`, `payment.paid()`, or `$payment->paid()`. It is true for `verified` and `paid`.

