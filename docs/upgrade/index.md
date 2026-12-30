# Upgrade Laravel Pardakht

Check the migrations and changes to refunds and payouts required when upgrading Laravel Pardakht.

The [changelog](https://github.com/spirket/laravel-pardakht/blob/main/CHANGELOG.md) has every change. These versions need a change in your application:

## Upgrading to 0.9.2

- **Stored payments:** if you use `PARDAKHT_STORE=true`, [publish the migrations](../stored/#publish) again and run them. A new one adds two indexes, and the file that you have stays as it is. On PostgreSQL with millions of payments, run it at a quiet hour, because it blocks writes to the tables until it ends.
- **Refunds:** give each refund of a payment its own ID. A second refund with the same ID isn't sent, and gets the answer of the first. After `unknown`, ask for the status of the refund.
- **Payouts:** a payout that another request is sending is `in_progress` and keeps its status. It was `failed` before.

## Upgrading to 0.9

- **Stored payments:** if you use `PARDAKHT_STORE=true`, [publish the migration](../stored/#publish). Keep the name of the file, so that a database that already has the tables doesn't create them again.
- **Default gateway:** without `PARDAKHT_GATEWAY`, an order that names no gateway now goes to the first gateway that takes its amount.
- **Go:** the interface of a gateway with payouts is now named `PayoutSender`. `Payer` is the person who pays.
- **Custom gateways:** read the mobile number from `order.Mobile()` in Go, or `order.mobile()` in Rust and PHP. It includes the mobile number of the payer.

## Upgrading to 0.4

- **IranDargah:** create a token in its panel, and set `IRANDARGAH_TOKEN` in place of `IRANDARGAH_MERCHANT_ID`. In code, the field is `Token` or `token`. In PHP, if you published `config/pardakht.php`, rename `merchant_id` to `token` there. Upgrade when no payment is open, because a payment that started before may fail to verify.

