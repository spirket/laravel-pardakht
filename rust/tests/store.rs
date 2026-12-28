use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::Application;
use laravel::db::{self, col, values};
use laravel::http::client::{self, FakeHandler, Request};
use laravel_pardakht::gateways::{Fake, Jibit};
use laravel_pardakht::{
    Code, Money, Order, PardakhtServiceProvider, Payment, Refund, Status, find, history, refund, refund_status, start,
    status, verify,
};
use serde_json::json;

// The package only copies its migration, so an application has it as its own.
laravel::db::migrations!(fn migrations = "database/migrations");

fn application(url: &str) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", url), ("PARDAKHT_STORE", "true")])
        .with_providers(|providers| {
            let jibit = Jibit {
                api_key: "k".into(),
                secret_key: "s".into(),
                ..Default::default()
            };
            providers.add(PardakhtServiceProvider::new().gateway(Fake::default()).gateway(jibit));
        })
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

async fn on(url: &str) {
    application(url).scope(async || store().await).await.unwrap();
    application(url)
        .scope(async || the_events_remember_a_refund().await)
        .await
        .unwrap();
    application(url)
        .scope(async || the_payment_never_goes_back().await)
        .await
        .unwrap();
    if !url.starts_with("mysql") {
        // A change of a table ends the test's own transaction there, and a failed query ends none.
        application(url)
            .scope(async || the_store_never_ends_a_transaction().await)
            .await
            .unwrap();
    }
}

/// Runs on the database in the variable, when it is set.
async fn on_variable(name: &str) {
    match std::env::var(name) {
        Ok(url) => on(&url).await,
        Err(_) => eprintln!("skipped: {name} isn't set"),
    }
}

#[laravel::test]
async fn sqlite() {
    on("sqlite::memory:").await;
}

#[laravel::test]
async fn postgres() {
    on_variable("PARDAKHT_TEST_POSTGRES_URL").await;
}

#[laravel::test]
async fn mysql() {
    on_variable("PARDAKHT_TEST_MYSQL_URL").await;
}

async fn store() -> laravel::Result<()> {
    let payment = start(Order {
        id: "1".into(),
        amount: Money::toman(250_000),
        callback_url: "https://shop.test/callback".into(),
        ..Default::default()
    })
    .await?;
    verify(&payment, None).await?;
    let asked = Refund {
        id: "r1".into(),
        amount: Money::toman(1),
        ..Default::default()
    };
    refund(&payment, asked).await?;

    let found = find("1").await?.unwrap();
    assert_eq!(
        (found.amount, &*found.token, found.status),
        (payment.amount, "fake-1", Status::Paid)
    );
    assert!(find("2").await?.is_none());

    let history = history("1").await?;
    let operations: Vec<_> = history.iter().map(|event| event.operation.as_str()).collect();
    assert_eq!(operations, ["start", "verify", "refund"]);
    assert_eq!(
        (&*history[2].refund_id, history[2].amount, &*history[2].status),
        ("r1", 10, "refunded")
    );

    Ok(())
}

fn order(gateway: &str) -> Order {
    Order {
        id: "1".into(),
        amount: Money::toman(250_000),
        callback_url: "https://shop.test/callback".into(),
        gateway: gateway.into(),
        ..Default::default()
    }
}

async fn the_events_remember_a_refund() -> laravel::Result<()> {
    let sent = Arc::new(AtomicUsize::new(0));
    let counted = sent.clone();
    let _http = client::fake()
        .with("*/tokens", json!({ "accessToken": "T" }))
        .with("*/refunds/*", json!({ "transfers": [] }))
        .with("*/purchases/refund", move |_: &Request| -> FakeHandler {
            match counted.fetch_add(1, Ordering::SeqCst) {
                0 => client::failed_connection(),
                _ => json!({ "transferId": "1".repeat(400) }).into(),
            }
        });
    let payment = Payment {
        id: "1".into(),
        gateway: "jibit".into(),
        status: Status::Paid,
        amount: Money::rial(1_000_000),
        token: "3301".into(),
        ..Default::default()
    };
    let half = Refund {
        id: "r1".into(),
        amount: Money::rial(500_000),
        ..Default::default()
    };
    for _ in 0..2 {
        laravel::cache::flush().await?;
        let error = refund(&payment, half.clone()).await.unwrap_err();
        assert_eq!(error.code, Code::UnknownResult);
    }
    assert_eq!(sent.load(Ordering::SeqCst), 1);
    refund_status(&payment, half.clone()).await.unwrap_err();
    for _ in 0..2 {
        laravel::cache::flush().await?;
        refund(&payment, half.clone()).await?;
    }
    assert_eq!(sent.load(Ordering::SeqCst), 2);
    let history = history("1").await?;
    assert_eq!(history.last().unwrap().tracking_code.chars().count(), 255);

    Ok(())
}

async fn the_payment_never_goes_back() -> laravel::Result<()> {
    let answers = ["SUCCESS", "IN_PROGRESS", "REVERSED"];
    let (asked, started) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let _http = client::fake()
        .with("*/tokens", json!({ "accessToken": "T" }))
        .with("*/purchases?*", move |_: &Request| -> FakeHandler {
            let state = answers[asked.fetch_add(1, Ordering::SeqCst)];
            json!({ "elements": [{ "amount": 2_500_000, "state": state }] }).into()
        })
        .with("*/purchases", move |_: &Request| -> FakeHandler {
            match started.fetch_add(1, Ordering::SeqCst) {
                0 => json!({ "purchaseId": 3301, "pspSwitchingUrl": "https://bank.test" }).into(),
                _ => client::response()
                    .status(400)
                    .json(json!({ "errors": [{ "code": "clientReferenceNumber.duplicated" }] }))
                    .into(),
            }
        });
    let stored = async || -> laravel::Result<(Status, String)> {
        let found = find("1").await?.unwrap();
        Ok((found.status, found.token))
    };

    let payment = start(order("jibit")).await?;
    assert_eq!(stored().await?, (Status::Pending, "3301".into()));
    verify(&payment, None).await?;
    assert_eq!(stored().await?, (Status::Paid, "3301".into()));
    status(&payment).await?; // a slow answer from before the verify
    assert_eq!(stored().await?, (Status::Paid, "3301".into()));
    let error = start(order("jibit")).await.unwrap_err();
    assert_eq!(error.code, Code::DuplicateOrder);
    assert_eq!(stored().await?, (Status::Paid, "3301".into()));
    status(&payment).await?;
    assert_eq!(stored().await?, (Status::Reversed, "3301".into()));
    assert_eq!(history("1").await?.len(), 5);

    Ok(())
}

async fn the_store_never_ends_a_transaction() -> laravel::Result<()> {
    let _http = client::fake()
        .with("*/tokens", json!({ "accessToken": "T" }))
        .with(
            "*/purchases?*",
            json!({ "elements": [{ "amount": 2_500_000, "state": "IN_PROGRESS" }] }),
        )
        .with(
            "*/purchases",
            json!({ "purchaseId": 3301, "pspSwitchingUrl": "https://bank.test" }),
        );
    let payment = start(order("jibit")).await?;
    db::query!("ALTER TABLE pardakht_payments RENAME TO away")
        .statement()
        .await?;
    db::transaction(async |_| {
        status(&payment).await?;
        db::table("pardakht_events")
            .filter(col("operation").eq("start"))
            .update(values! { bank_code: "kept" })
            .await
    })
    .await?;
    db::query!("ALTER TABLE away RENAME TO pardakht_payments")
        .statement()
        .await?;
    let codes: Vec<_> = history("1").await?.into_iter().map(|event| event.bank_code).collect();
    assert_eq!(codes, ["kept", ""]);

    Ok(())
}
