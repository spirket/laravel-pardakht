# A fake gateway for development and tests

The fake gateway pays without a bank, and fails with a code when you ask it to.

The `fake` gateway pays without a bank. The customer comes straight back, and the payment is paid, by the order's payer when it has one. It refuses to work in production.

| | |
| --- | --- |
| **Go** | `fake.New()`, from `github.com/spirket/laravel-pardakht/fake` |
| **Rust** | `gateways::Fake::default()` |
| **PHP** | `PARDAKHT_FAKE=true` |

To see how your application handles a failure, give it a code, and each verify fails with it:

| | |
| --- | --- |
| **Go** | `&fake.Gateway{Fails: pardakht.UnknownResult}` |
| **Rust** | `Fake { fails: Some(Code::UnknownResult), ..Default::default() }` |
| **PHP** | `config(['pardakht.gateways.fake.fails' => Code::UnknownResult])` |

The requests go through Laravel's own HTTP client, so its fakes work too.

