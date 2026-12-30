# Configure Laravel Pardakht

Look up Laravel Pardakht environment variables and defaults for payment gateways, callbacks and stored transactions.

Set these variables in `.env`. The variables of each gateway are in [Gateways](../gateways/index.md):

| Variable | Default | Description |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | The first gateway that takes the amount | The gateway for an order that names none |
| `PARDAKHT_TIMEOUT` | `30` | The most seconds for one request |
| `PARDAKHT_LOG_BODIES` | `false` | Adds the content of requests and answers to the log |
| `PARDAKHT_STORE` | `false` | Stores payments and events in [two tables](../stored/index.md) |
| `PARDAKHT_FAKE` | `false` | PHP only. Turns on the `fake` gateway |
| `PARDAKHT_LOG_CHANNEL` | Laravel's | PHP only. The log channel |
| `PARDAKHT_CACHE_STORE` | Laravel's | PHP only. The cache store |

In PHP, you may publish the configuration file:

```sh
php artisan vendor:publish --tag=pardakht-config
```

[Accounts from your database](../several/#accounts) take priority over the gateways in the settings.

