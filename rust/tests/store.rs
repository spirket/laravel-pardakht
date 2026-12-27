use laravel::Application;
use laravel_pardakht::gateways::Fake;
use laravel_pardakht::{Money, Order, PardakhtServiceProvider, Refund, Status, find, history, refund, start, verify};

// The package only copies its migration, so an application has it as its own.
laravel::db::migrations!(fn migrations = "database/migrations");

fn application(url: &str) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", url), ("PARDAKHT_STORE", "true")])
        .with_providers(|providers| {
            providers.add(PardakhtServiceProvider::new().gateway(Fake::default()));
        })
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

async fn on(url: &str) {
    application(url).scope(async || store().await).await.unwrap();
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
