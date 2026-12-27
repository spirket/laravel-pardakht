//! Alone in its file, because another test's thread can switch off the lines that it reads.

use std::io;
use std::sync::{Arc, Mutex};

use laravel::Application;
use laravel::http::client;
use laravel_pardakht::gateways::Digipay;
use laravel_pardakht::{Callback, Customer, Money, Order, PardakhtServiceProvider, Payment, start, verify};
use serde_json::json;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(line)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn logs_have_no_secrets() {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let digipay = Digipay {
        client_id: "c".into(),
        client_secret: "s3cret".into(),
        username: "u".into(),
        password: "pa55word".into(),
        ..Default::default()
    };
    let work = async {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(PardakhtServiceProvider::new().gateway(digipay));
            })
            .with_envs([("PARDAKHT_LOG_BODIES", "true")])
            .create();
        app.scope(async || {
            let _http = client::fake()
                .with(
                    "*/oauth/token",
                    json!({ "access_token": "T0KEN-VALUE", "expires_in": 100 }),
                )
                .with(
                    "*",
                    json!({ "result": { "status": 9011, "message": "کارت 6037991234561234 موبایل 09121234567" } }),
                );
            let order = Order {
                customer: Customer {
                    mobile: "09121234567".into(),
                    ..Default::default()
                },
                id: "1".into(),
                amount: Money::toman(250_000),
                callback_url: "https://shop.test/callback".into(),
                ..Default::default()
            };
            start(order).await.unwrap_err();
            let payment = Payment {
                token: "t1cket".into(),
                id: "1".into(),
                gateway: "digipay".into(),
                amount: Money::rial(1000),
                ..Default::default()
            };
            let callback = [("providerId", "1"), ("amount", "1000"), ("trackingCode", "77")];
            verify(&payment, Callback::from(callback)).await.unwrap_err();
        })
        .await;
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(work);

    let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    for secret in [
        "s3cret",
        "pa55word",
        "T0KEN-VALUE",
        "6037991234561234",
        "09121234567",
        "t1cket",
    ] {
        assert!(!log.contains(secret), "{secret} is in {log}");
    }
    for part in [
        "603799******1234",
        "bank_code=\"9011\"",
        "error=\"unknown_result\"",
        "ERROR",
        "pardakht: verify failed",
        "http_status=200",
        "duration_ms=",
        "payment_id=\"1\"",
        "pardakht: callback",
    ] {
        assert!(log.contains(part), "{part} is not in {log}");
    }
}
