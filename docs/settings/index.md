# Settings of Laravel Pardakht

Every variable of the package and what it is unless you set it.

| Variable | Unless set | |
| --- | --- | --- |
| `PARDAKHT_GATEWAY` | The first one that takes payments | The gateway of an order that names none |
| `PARDAKHT_TIMEOUT` | `30` | The seconds that one request may take |
| `PARDAKHT_LOG_BODIES` | `false` | Adds what is sent and received to the log |
| `PARDAKHT_STORE` | `false` | Keeps payments and events in two tables |
| `PARDAKHT_FAKE` | `false` | PHP: turns on the `fake` gateway |
| `PARDAKHT_LOG_CHANNEL` | Laravel's | PHP: the log channel |
| `PARDAKHT_CACHE_STORE` | Laravel's | PHP: the cache store |

In PHP, get the config file with `php artisan vendor:publish --tag=pardakht-config`.

