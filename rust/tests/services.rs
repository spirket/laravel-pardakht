use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use laravel::Application;
use laravel::event;
use laravel::http::client::{self, FakeHandler, Request};
use laravel_pardakht::gateways::{Fake, Jibit, Vandar};
use laravel_pardakht::{
    Code, Gateway, Money, Operation, Order, PardakhtServiceProvider, Payout, PayoutFinished, Status, available,
    balance_of, send_payout, start,
};
use serde_json::json;

fn vandar() -> Application {
    let gateway = Vandar {
        business: "shop".into(),
        refresh_token: "first".into(),
        ..Default::default()
    };

    create(
        PardakhtServiceProvider::new().gateway(gateway).gateway(Fake::default()),
        &[],
    )
}

fn create(provider: PardakhtServiceProvider, env: &[(&str, &str)]) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(provider);
        })
        .with_envs(env.iter().copied())
        .create()
}

#[laravel::test]
async fn the_refresh_token_of_vandar_rotates() {
    vandar()
        .scope(async || {
            let logins = Arc::new(AtomicUsize::new(0));
            let valid = Arc::new(Mutex::new(String::new())); // the access token that Vandar takes now
            let (counted, given, asked) = (logins.clone(), valid.clone(), valid.clone());
            let refresh = ["first", "second", "third"];
            let _http = client::fake()
                .with("*/refreshtoken", move |request: &Request| -> FakeHandler {
                    let n = counted.fetch_add(1, Ordering::SeqCst);
                    assert_eq!(request.data()["refreshtoken"], refresh[n]);
                    let (token, next) = (format!("access of {}", refresh[n + 1]), refresh[n + 1]);
                    given.lock().unwrap().clone_from(&token);
                    json!({ "access_token": token, "refresh_token": next, "expires_in": 432_000 }).into()
                })
                .with("*/balance", move |request: &Request| -> FakeHandler {
                    let token = format!("Bearer {}", asked.lock().unwrap());
                    if request.header("Authorization") != Some(&token) {
                        return client::response().status(401).json(json!({})).into();
                    }
                    json!({ "data": { "wallet_deductible_amount": 5 } }).into()
                });
            let ask = async || {
                let balances = tokio::join!(balance_of("vandar"), balance_of("vandar"), balance_of("vandar"));
                for balance in [balances.0, balances.1, balances.2] {
                    assert_eq!(balance.unwrap(), Money::toman(5));
                }
            };

            ask().await;
            "another".clone_into(&mut valid.lock().unwrap()); // the access token ends early
            ask().await;
            assert_eq!(logins.load(Ordering::SeqCst), 2);
        })
        .await;
}

#[laravel::test]
async fn payouts_have_their_own_event() {
    vandar()
        .scope(async || {
            let events = event::fake();
            let _http = client::fake().with("*", |_: &Request| -> FakeHandler { client::failed_connection() });
            let payout = Payout {
                id: "p1".into(),
                gateway: "vandar".into(),
                amount: Money::toman(5000),
                iban: "IR04 0620 0000 0020 3505 2820 03".into(),
                reason: "GDDS".into(),
                ..Default::default()
            };
            let error = send_payout(payout).await.unwrap_err();
            assert_eq!(error.payout.unwrap().iban, "IR040620000000203505282003");
            let dispatched = events.dispatched::<PayoutFinished>();
            let [event] = &dispatched[..] else {
                panic!("got {dispatched:?}");
            };
            assert_eq!(
                (event.operation, event.payout.status),
                (Operation::Payout, Status::Unknown)
            );
            assert_eq!(event.error.as_ref().unwrap().code, Code::UnknownResult);

            // A company without settings for payments is not on the checkout page, and is not the
            // default.
            let choices = available(Money::toman(5000)).await.unwrap();
            assert_eq!(choices.iter().map(|info| &*info.name).collect::<Vec<_>>(), ["fake"]);
            let order = Order {
                id: "1".into(),
                amount: Money::toman(5000),
                callback_url: "https://shop.test/callback".into(),
                ..Default::default()
            };
            assert_eq!(start(order).await.unwrap().gateway, "fake");
        })
        .await;
}

#[laravel::test]
async fn each_service_has_its_own_settings() {
    let provider = PardakhtServiceProvider::new().gateway(Jibit::default());
    let env = [("JIBIT_PAYOUT_API_KEY", "k"), ("JIBIT_PAYOUT_SECRET_KEY", "s")];
    create(provider, &env)
        .scope(async || {
            let error = balance_of("jibit").await.unwrap_err();
            assert_eq!((error.code, error.status), (Code::Unsupported, None));
            assert!(error.to_string().contains("this needs Jibit's payout_iban"), "{error}");
        })
        .await;
    let info = Jibit::default().info();
    assert_eq!(info.kind, laravel_pardakht::Kind::Services);
}
