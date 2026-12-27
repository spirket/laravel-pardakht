# Before you go live with a gateway

The tests used no real merchant account, so try your gateway with a small payment first.

1. Pay a small amount with a real card, and look at the payment in the gateway's panel.
2. Cancel a payment, and open the callback of a paid one twice.
3. Register your server's IP address and your domain in the gateway's panel.
4. When you have several servers, use a cache that they share, such as Redis. The package keeps its locks and access tokens there.
5. Run the [job](../lost/index.md) for the payments that are `pending` or `unknown`.
6. If a gateway answers something else than its documentation says, please [open an issue](https://github.com/spirket/laravel-pardakht/issues) with the line from the log.

