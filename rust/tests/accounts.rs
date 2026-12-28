use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use laravel::Application;
use laravel::http::client;
use laravel_pardakht::gateways::{Fake, Jibit, Zarinpal};
use laravel_pardakht::{
    Callback, Code, GatewayAccount, Info, Money, Order, PardakhtServiceProvider, Payer, PayerCheck, PayerMatch,
    Payment, Status, available, balance_of, gateways, start, verify,
};
use serde_json::json;

fn zarinpal() -> Zarinpal {
    Zarinpal {
        merchant_id: "provider".into(),
        ..Default::default()
    }
}

fn create(provider: PardakhtServiceProvider) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(provider);
        })
        .create()
}

fn paid() -> Callback {
    [("Authority", "A1"), ("Status", "OK")].into()
}

fn order(id: &str, gateway: &str) -> Order {
    Order {
        id: id.into(),
        amount: Money::toman(250_000),
        callback_url: "https://shop.test/callback".into(),
        gateway: gateway.into(),
        ..Default::default()
    }
}

fn account(name: &str, driver: &str, setting: (&str, &str), priority: i64) -> GatewayAccount {
    GatewayAccount {
        name: name.into(),
        driver: driver.into(),
        settings: [(setting.0.into(), setting.1.into())].into(),
        active: true,
        priority,
        limit: None,
    }
}

fn names(infos: &[Info]) -> Vec<&str> {
    infos.iter().map(|info| &*info.name).collect()
}

#[laravel::test]
async fn accounts_come_from_the_application_in_each_operation() {
    let calls = Arc::new(AtomicUsize::new(0));
    let accounts = Arc::new(Mutex::new(vec![
        account("zibal-1", "zibal", ("merchant", "z1"), 3),
        account("zarinpal-2", "zarinpal", ("merchant_id", "second"), 2),
        GatewayAccount {
            limit: Some(Money::toman(100_000)),
            ..account("zarinpal-1", "zarinpal", ("merchant_id", "small"), 1)
        },
        GatewayAccount {
            active: false,
            ..account("off", "nextpay", ("api_key", "k"), 0)
        },
        account("broken", "jibit", ("api_key", "only this"), 0),
        account("strange", "nobody", ("key", "k"), 0),
    ]));
    let provider = PardakhtServiceProvider::new().gateway(zarinpal()).gateways_using({
        let (calls, accounts) = (calls.clone(), accounts.clone());
        move || {
            calls.fetch_add(1, Ordering::SeqCst);
            let accounts = accounts.lock().unwrap().clone();
            async move { Ok(accounts) }
        }
    });
    create(provider)
        .scope(async || {
            let answer =
                json!({ "data": { "code": 100, "authority": "A1", "ref_id": 7 }, "trackId": 1, "result": 100 });
            let http = client::fake().with("*", answer);
            let last = || http.sent().last().unwrap().data()["merchant_id"].clone();

            let all = gateways().await.unwrap();
            assert_eq!(names(&all), ["zarinpal-1", "zarinpal-2", "zibal-1"]);
            assert_eq!(all[0].max, Some(Money::toman(100_000)));
            // One for each gateway: the first that takes the amount.
            let large = available(Money::toman(250_000)).await.unwrap();
            assert_eq!(names(&large), ["zarinpal-2", "zibal-1"]);
            let small = available(Money::toman(5_000)).await.unwrap();
            assert_eq!(names(&small), ["zarinpal-1", "zibal-1"]);

            calls.store(0, Ordering::SeqCst);
            let payment = start(Order {
                fallback: vec!["zibal".into()],
                ..order("1", "")
            })
            .await
            .unwrap();
            assert_eq!(payment.gateway, "zarinpal-2");
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert_eq!(start(order("2", "zibal")).await.unwrap().gateway, "zibal-1");
            for (name, code) in [
                ("zarinpal-1", Code::AmountOutOfRange),
                ("off", Code::Unsupported),
                ("nextpay", Code::Unsupported),
                ("broken", Code::Unsupported),
                ("mellat", Code::Unsupported),
            ] {
                assert_eq!(start(order("2", name)).await.unwrap_err().code, code, "{name}");
            }

            // An admin turns the account off, which works at once and keeps its payments.
            *accounts.lock().unwrap() = vec![GatewayAccount {
                active: false,
                ..account("zarinpal-2", "zarinpal", ("merchant_id", "changed"), 1)
            }];
            assert!(gateways().await.unwrap().is_empty());
            assert_eq!(start(order("3", "")).await.unwrap_err().code, Code::Unsupported);
            assert!(verify(&payment, paid()).await.unwrap().paid());
            assert_eq!(last(), "changed");
            // And a payment from before the accounts still has the gateway of the provider.
            let before = Payment {
                id: "9".into(),
                gateway: "zarinpal".into(),
                amount: Money::rial(1000),
                token: "A1".into(),
                ..Default::default()
            };
            assert!(verify(&before, paid()).await.unwrap().paid());
            assert_eq!(last(), "provider");

            accounts.lock().unwrap().clear();
            assert_eq!(names(&gateways().await.unwrap()), ["zarinpal"]);
        })
        .await;
}

#[laravel::test]
async fn accounts_that_cannot_be_read() {
    let down =
        PardakhtServiceProvider::new().gateways_using(async || Err(laravel::abort_with(500, "the database is down")));
    create(down)
        .scope(async || {
            let http = client::fake();
            let error = start(order("1", "")).await.unwrap_err();
            assert_eq!((error.code, error.status), (Code::UnknownError, Some(Status::Failed)));
            let payment = Payment {
                id: "1".into(),
                gateway: "zarinpal".into(),
                amount: Money::rial(1000),
                token: "A1".into(),
                ..Default::default()
            };
            let error = verify(&payment, paid()).await.unwrap_err();
            assert_eq!(error.status, Some(Status::Unknown));
            assert!(gateways().await.is_err());
            http.assert_sent_count(0);
        })
        .await;
}

#[laravel::test]
async fn an_account_at_a_gateway_of_the_application() {
    let provider = PardakhtServiceProvider::new()
        .driver("mine", |name| Fake { name, fails: None })
        .gateways_using(async || Ok(vec![account("mine-1", "mine", ("key", "k"), 1)]));
    create(provider)
        .scope(async || {
            // A server needs futures that it can send to another thread.
            let started = laravel::task::spawn(start(order("1", "mine")));
            assert_eq!(started.await.unwrap().unwrap().gateway, "mine-1");
            let balance = laravel::task::spawn(balance_of("mine"));
            assert_eq!(balance.await.unwrap().unwrap_err().code, Code::Unsupported);
        })
        .await;
}

#[laravel::test]
async fn the_payer_that_a_gateway_enforces() {
    let provider = PardakhtServiceProvider::new()
        .gateway(Fake::default())
        .gateway(zarinpal());
    create(provider)
        .scope(async || {
            let payer = Payer {
                national_code: "0012345679".into(),
                cards: vec!["6037-9912-3456-1234".into(), "5022291111115995".into()],
                ..Default::default()
            };
            let one = Payer {
                cards: payer.cards[..1].to_vec(),
                ..Default::default()
            };
            let infos = gateways().await.unwrap();
            assert_eq!(infos[0].enforces(&payer), [PayerCheck::NationalCode, PayerCheck::Cards]);
            assert_eq!(infos[1].enforces(&payer), []);
            assert_eq!(infos[1].enforces(&one), [PayerCheck::Card]);

            let payment = start(Order {
                payer,
                ..order("1", "")
            })
            .await
            .unwrap();
            let hash = "3BF0EF05D67F6BCDC1E15185E58BD67B0E54FDB7DBEF03062EF0E9FCC01CE91F";
            assert_eq!(payment.payer.as_ref().unwrap().cards[hash], "603799******1234");
            let payment = verify(&payment, None).await.unwrap();
            assert_eq!(payment.payer_matched, Some(PayerMatch::Yes));

            let payment = start(order("2", "")).await.unwrap();
            assert_eq!(verify(&payment, None).await.unwrap().payer_matched, None);

            let wrong = Payer {
                mobile: "912".into(),
                ..Default::default()
            };
            let error = start(Order {
                payer: wrong,
                ..order("3", "")
            })
            .await
            .unwrap_err();
            assert_eq!(error.code, Code::InvalidRequest);
        })
        .await;
}

#[laravel::test]
async fn payer_checks_that_the_gateway_does_not_have() {
    let jibit = Jibit {
        api_key: "k".into(),
        secret_key: "s".into(),
        ..Default::default()
    };
    let error = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("JIBIT_PAYER_CHECKS", "national_code,mobile")])
        .with_providers(|providers| {
            providers.add(PardakhtServiceProvider::new().gateway(jibit));
        })
        .create()
        .boot()
        .await
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("JIBIT_PAYER_CHECKS can't have `mobile`"),
        "{error:#}"
    );
}

#[cfg(feature = "store")]
#[laravel::test]
async fn the_migration_is_only_published() {
    use laravel::testing::prelude::*;

    let base = std::env::temp_dir().join(format!("pardakht-{}", std::process::id()));
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_BASE_PATH", base.to_str().unwrap())])
        .with_providers(|providers| {
            providers.add(PardakhtServiceProvider::new().gateway(Fake::default()));
        })
        .create();
    app.command("pardakht:publish migrations").await.assert_successful();
    let path = base.join("database/migrations/2026_12_26_000000_create_pardakht_tables.rs");
    let published = std::fs::read_to_string(&path).unwrap();
    assert!(published.contains("pardakht_payments"));

    let indexes = base.join("database/migrations/2026_12_27_000000_add_indexes_to_pardakht_tables.rs");
    assert!(indexes.exists());

    std::fs::write(&path, "mine").unwrap();
    app.command("pardakht:publish migrations").await.assert_successful();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "mine");
    app.command("pardakht:publish views").await.assert_failed();
    std::fs::remove_dir_all(&base).unwrap();
}
