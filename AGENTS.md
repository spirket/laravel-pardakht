# laravel-pardakht

Payments through Iranian gateways and buy now, pay later services for Laravel in Go, Rust, and PHP. One repository has three packages with the same features: a Go module at the root, a Rust crate in `rust/`, and a Composer package in `php/`.

To use the package in an application, read `resources/boost/skills/laravel-pardakht/SKILL.md` instead. This file is for changing the package.

## Layout

The packages have a light CQRS. An action changes something at a gateway, a query only reads, and both go through one runner. A gateway only talks to its bank, and the core knows no gateway by name.

| Path | Has |
| --- | --- |
| `actions.go`, `rust/src/actions.rs`, the first half of `php/src/Pardakht.php` | Start, verify, settle, reverse, refund, deliver, and update |
| `queries.go`, `rust/src/queries.rs`, the second half of `php/src/Pardakht.php` | The gateways, what is available, and the status of payments and refunds |
| `services.go`, `rust/src/services.rs`, the end of the queries in `php/src/Pardakht.php` | Inquiries and payouts, which have no payment. `vandar`, `jibit`, and `nextpay` have them, and `aqayepardakht` has payouts |
| `run.go`, `rust/src/run.rs`, `php/src/Runner.php` | What is the same for every operation: the lock, the status after an error, logs, the store, and the event |
| `once.go`, `rust/src/once.rs`, `Runner::once()` | What was sent of the refunds and the payouts, so that the same ID never goes twice |
| `accounts.go`, `rust/src/accounts.rs`, `php/src/{Gateways,GatewayAccount}.php` | Which gateway an operation gets: the accounts of the application, asked once in each operation and never kept, or the ones of the settings |
| `payer.go`, `rust/src/payer.rs`, `php/src/Payer*.php` | Who must pay, what a gateway enforces of it, and whether they are who paid |
| `drivers/`, `rust/src/gateways/mod.rs`, `Gateways::DRIVERS` | The names that an account's driver can have |
| `publish.go`, `rust/src/publish.rs`, `php/src/PardakhtServiceProvider.php` | Copying the migrations into the application |
| `http.go`, `rust/src/{client,body}.rs`, `php/src/{Client,Body,Response}.php` | Requests, answers, and access tokens |
| `gateway.go`, `rust/src/gateway.rs`, `php/src/{Contracts,Gateways/Driver.php}` | What a gateway is |
| `zarinpal/` and the like, `rust/src/gateways/`, `php/src/Gateways/` | One gateway each |
| `mask.*`, `php/src/Mask.php` | What never goes to a log |
| `store.*`, `php/src/Store.php` | The two tables, which only the application's own migrations make. A payment there never goes back to an earlier status. A new change of the tables is a new migration, and the package must work without it. The migrations are in `database/migrations/`, `rust/database/migrations/`, and `php/database/migrations/` |
| `testdata/*.json` | The requests, answers, and results of each gateway, which all three packages test. `rust/testdata/` has a copy |
| `tools/docs/` | `build.js`, which makes the site from `README.md` and `README.fa.md`: each `##` heading is a page |
| `docs/` | The site on GitHub Pages. Only `style.css`, `site.js`, `fonts/`, and `images/` are written by hand |

## Adding a gateway

1. Read its own documentation. If it isn't public, take the facts from other open packages that work with it, and only what they agree on. Write your own code, say in the gateway's comment that it follows them, and add it to the second row of "Where each gateway comes from".
2. Write its cases in `testdata/<name>.json`: start, verify, verify again, a customer who canceled, a callback of another payment, another amount, a lost answer, no callback, and each other operation. Copy the file to `rust/testdata/`.
3. Write the gateway in the three languages. `nextpay` is a short example, `jibit` has access tokens and refunds, and `torobpay` has a credit service.
4. Add it to `drivers/drivers.go`, `rust/tests/gateways.rs`, `rust/src/gateways/mod.rs`, `php/src/Gateways.php`, and `php/config/pardakht.php`.
5. Add it to the tables in both READMEs and to the lists in `composer.json`, the skill, and `rust/README.md`.

## Checks

```shell
gofmt -l . && go vet ./... && go test -race ./...
cd rust && cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --all-features
composer install && composer test && composer analyse && composer format -- --test
cd tools/docs && npm install && npm run build
```

PostgreSQL and MySQL are tested only when `PARDAKHT_TEST_POSTGRES_URL` and `PARDAKHT_TEST_MYSQL_URL` are set, and `PARDAKHT_TEST_DATABASE_URL` for PHP.

## Rules

- Keep it light: no command bus, no handler classes, and no layer that has only one caller and adds nothing.
- Change Go, Rust, and PHP together, with a case in `testdata`.
- The gateway's documentation, or the packages that work with it, decide what a code means. A code that isn't there is `unknown_error`, never a guess.
- When it isn't certain that the money didn't move, the status is `unknown`, never `failed`.
- When a second verify is an error at the gateway, ask for the status first. The same goes for a verify without a callback, when the gateway says not paid while the customer is still at the bank.
- Compare the callback's id with the payment's, and the amount wherever the gateway tells it.
- Amounts are rials everywhere but in the requests of the gateways that count in tomans.
- Keys, tokens, and whole card numbers never go to a log, an error, or the store.
- Logs, the store, the cache, and listeners can't fail a payment.
- What an inquiry asks and answers never goes to a log, and it has no event.
- Nothing of the package is loaded by itself: no migration, route, or view. The application publishes them.
- An answer of the application about its accounts is never kept after the operation, because Octane and queue workers live long.
- `payer_checks` has only what the gateway's documentation says that it enforces. A check that the gateway must turn on for the shop comes from `PAYER_CHECKS`. A card's hash comes only from the gateway's own answer, never from the callback.
- The payer's national code and whole cards never go on the payment.
- The guide doesn't tell what was tested or not.
- Tests never use a real account.
- Write each change of the guide in `README.md` and `README.fa.md`, then build the site. Never edit a page in `docs/`. A new `##` heading needs its name in `order` in `build.js`, with a title and a summary in both languages, and a new `###` heading its name in `parts`.
- `docs/` and `tools/` have a `go.mod` only to keep them out of the module that Go downloads.
- Don't publish, tag, or change a version. The maintainer does that.
