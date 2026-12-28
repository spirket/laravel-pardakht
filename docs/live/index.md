# Prepare a gateway for production

What to check before real customers pay through a new gateway.

Do these steps for each new gateway:

1. Pay a small amount with a real card, and find the payment in the gateway's panel.
2. Cancel a payment, and open the callback of a paid one twice.
3. Register your server's IP address and your domain in the gateway's panel.
4. If you have several servers, use a cache that they share, such as Redis. The package keeps its locks, access tokens, and sent refunds there, so don't clear it while you have open refunds. Laravel's `database` cache in PHP never deletes an expired row that nothing reads again. With it, delete the rows of `cache` whose `expiration` has passed once a day.
5. Run the [job](../lost/index.md) for `pending` and `unknown` payments.

If a gateway returns something that its documentation doesn't have, please [open an issue](https://github.com/spirket/laravel-pardakht/issues) with the line from the log.

