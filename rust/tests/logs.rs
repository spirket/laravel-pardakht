//! Alone in its file, because another test's thread can switch off the lines that it reads.

use std::io;
use std::sync::{Arc, Mutex};

use laravel::Application;
use laravel::http::client;
use laravel_pardakht::gateways::{AqayePardakht, Digipay, Jibit, NextPay};
use laravel_pardakht::{
    Callback, Customer, Money, Order, PardakhtServiceProvider, Payment, account_of, address_of, balance_of,
    foreigner_of, identity_of, signers_of, start, verify,
};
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

/// What `work` logs.
fn logged(work: impl Future<Output = ()>) -> String {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(work);
    let log = log.0.lock().unwrap().clone();

    String::from_utf8(log).unwrap()
}

#[test]
fn logs_have_no_secrets() {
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
    let log = logged(work);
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

    inquiries();
}

/// Not a test of its own, for the reason at the top.
fn inquiries() {
    let work = async {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(
                    PardakhtServiceProvider::new()
                        .gateway(Jibit::default())
                        .gateway(NextPay::default())
                        .gateway(AqayePardakht::default()),
                );
            })
            .with_envs([
                ("PARDAKHT_LOG_BODIES", "true"),
                ("JIBIT_INQUIRY_API_KEY", "k3y"),
                ("JIBIT_INQUIRY_SECRET_KEY", "s3cret"),
                ("NEXTPAY_WID", "w1d"),
                ("NEXTPAY_AUTH", "auth-secret"),
                ("NEXTPAY_INQUIRY_API", "1nquiry"),
                ("AQAYEPARDAKHT_PIN", "shop-pin"),
                ("AQAYEPARDAKHT_ACCOUNT", "acc0unt"),
                ("AQAYEPARDAKHT_CODE", "c0de"),
            ])
            .create();
        app.scope(async || {
            let owner = json!({ "firstName": "الناز", "lastName": "نوروزی", "fatherName": "رضا" });
            let _http = client::fake()
                .with("*/tokens/generate", json!({ "accessToken": "T0KEN-VALUE" }))
                .with(
                    "*/services/postal*",
                    json!({ "code": "1894156963", "addressInfo": { "address": "خیابان زنهاری", "street": "زنهاری" } }),
                )
                .with("*/getmoney", json!({ "status": "success", "money": 5 }))
.with("*/get_balance", json!({ "code": 200, "withdrawableBalanceIRR": 50 }))
.with("*/sabtahval", json!({ "code": 200, "data": { "match": true, "national_id": "0011111111", "jalali_birth": "13700131", "first_name": "الناز" } }))
                .with(
                    "*/services/foreigners/*",
                    json!({ "fida": "0111111111", "foreignerIdentityInfo": {
                        "firstName": "سیدحمزه", "lastName": "وحدت", "ancestorName": "جان علی",
                    } }),
                )
                .with(
                    "*/services/identity/legal*",
                    json!({ "nationalCode": "10101234567", "legalIdentityInfo": {
                        "name": "الکترونیک شمال", "signatureInfo": "دو نفر", "members": [{ "lastName": "میرسپاسی" }],
                    } }),
                )
                .with(
                    "*/services/identity*",
                    json!({ "nationalCode": "0011111111", "birthDate": "13700131", "identityInfo": owner }),
                )
                .with(
                    "*",
                    json!({ "number": "6362141142165890", "ibanInfo": {
                        "iban": "IR040620000000203505282003", "depositNumber": "0203505282003", "owners": [owner],
                    } }),
                );
            account_of("jibit", "6362141142165890").await.unwrap();
            account_of("jibit", "IR040620000000203505282003").await.unwrap();
            identity_of("jibit", "0011111111", "13700131").await.unwrap();
            address_of("jibit", "1894156963").await.unwrap();
            foreigner_of("jibit", "0111111111").await.unwrap();
            signers_of("jibit", "10101234567").await.unwrap();
identity_of("nextpay", "0011111111", "13700131").await.unwrap();
balance_of("nextpay").await.unwrap();
balance_of("aqayepardakht").await.unwrap();
        })
        .await;
    };

    let log = logged(work);
    for secret in [
        "k3y",
        "s3cret",
        "w1d",
        "auth-secret",
        "1nquiry",
        "acc0unt",
        "c0de",
        "T0KEN-VALUE",
        "6362141142165890",
        "0620000000203505282003",
        "0203505282003",
        "0011111111",
        "سیدحمزه",
        "وحدت",
        "جان علی",
        "0111111111",
        "10101234567",
        "میرسپاسی",
        "الکترونیک",
        "دو نفر",
        "13700131",
        "1894156963",
        "الناز",
        "نوروزی",
        "رضا",
        "زنهاری",
    ] {
        assert!(!log.contains(secret), "{secret} is in {log}");
    }
    for part in ["pardakht: account", "636214******5890"] {
        assert!(log.contains(part), "{part} is not in {log}");
    }
}
