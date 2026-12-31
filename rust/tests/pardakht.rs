use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use async_trait::async_trait;
use laravel::Application;
use laravel::axum::body::to_bytes;
use laravel::event;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel_pardakht::gateways::{Fake, Jibit, Saman, TorobPay, Zarinpal, Zibal};
use laravel_pardakht::{
    Callback, Client, Code, Gateway, Info, Kind, Money, Operation, OperationFinished, Order, PardakhtServiceProvider,
    Payment, Request, Result, Status, available, gateways, redirect, reverse, start, verify,
};
use serde_json::json;

fn zarinpal() -> Zarinpal {
    Zarinpal {
        merchant_id: "first".into(),
        ..Default::default()
    }
}

fn configure(provider: PardakhtServiceProvider) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(provider);
        })
}

fn create() -> Application {
    let provider = PardakhtServiceProvider::new()
        .gateway(zarinpal())
        .gateway(Fake::default())
        .gateway(Fake {
            name: "broken".into(),
            fails: Some(Code::VerifyExpired),
        });

    configure(provider).create()
}

fn paid() -> Callback {
    [("Authority", "A1"), ("Status", "OK")].into()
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

fn started(gateway: &str) -> Payment {
    Payment {
        id: "1".into(),
        gateway: gateway.into(),
        amount: Money::rial(1000),
        token: "A1".into(),
        ..Default::default()
    }
}

#[laravel::test]
async fn several_gateways_and_accounts_are_active_at_once() {
    let provider = PardakhtServiceProvider::new()
        .gateway(zarinpal())
        .gateway(Zibal {
            merchant: "zibal".into(),
            ..Default::default()
        })
        .gateway(Zarinpal {
            name: "shop-2".into(),
            ..Default::default()
        });
    let app = configure(provider)
        .with_envs([("SHOP_2_MERCHANT_ID", "second")])
        .create();
    app.scope(async || {
        let names: Vec<_> = gateways().await.unwrap().into_iter().map(|info| info.name).collect();
        assert_eq!(names, ["zarinpal", "zibal", "shop-2"]);

        let http = client::fake().with("*", json!({ "data": { "code": 100, "authority": "A1" } }));
        let payment = start(order("shop-2")).await.unwrap();
        verify(&payment, paid()).await.unwrap();
        assert!(http.sent().iter().all(|sent| sent.data()["merchant_id"] == "second"));
        http.assert_sent_count(2);

        start(order("")).await.unwrap();
        http.assert_sent(|sent| sent.data()["merchant_id"] == "first");
    })
    .await;
}

#[laravel::test(app = create)]
async fn fallback_only_when_the_payment_cannot_start(_app: Application) {
    let _http = client::fake().with("*", client::failed_connection());
    let order = Order {
        fallback: vec!["fake".into()],
        ..order("zarinpal")
    };
    let payment = start(order).await.unwrap();
    assert_eq!((&*payment.gateway, payment.status), ("fake", Status::Pending));

    let error = verify(&started("zarinpal"), paid()).await.unwrap_err();
    assert_eq!(error.code, Code::UnknownResult);
}

/// A gateway whose payment the application shows in its own page, as laravel-card-to-card does.
struct InPlace;

#[async_trait]
impl Gateway for InPlace {
    fn info(&self) -> Info {
        Info::new("", "in_place", "", Kind::Facilitator)
    }

    async fn start(&self, _: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        payment.token = format!("t-{}", order.id);

        Ok(())
    }

    async fn verify(&self, _: &Client, _: &mut Payment, _: Option<&Callback>) -> Result<()> {
        Ok(())
    }
}

/// A gateway whose bank is at this address.
struct Moved(String);

#[async_trait]
impl Gateway for Moved {
    fn info(&self) -> Info {
        Info::new("", "moved", "", Kind::Facilitator)
    }

    async fn start(&self, client: &Client, _: &Order, payment: &mut Payment) -> Result<()> {
        let res = client
            .send(Request::post(&*self.0).json(json!({ "key": "s3cret" })))
            .await?;
        payment.token = res.status.to_string();

        Ok(())
    }

    async fn verify(&self, _: &Client, _: &mut Payment, _: Option<&Callback>) -> Result<()> {
        Ok(())
    }
}

#[laravel::test]
async fn redirects_of_a_gateway_are_not_followed() {
    let bank = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", bank.local_addr().unwrap());
    let requests = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&requests);
    thread::spawn(move || {
        for stream in bank.incoming() {
            let mut stream = stream.unwrap();
            count.fetch_add(1, Ordering::SeqCst);
            let _ = stream.read(&mut [0; 4096]);
            let _ = stream.write_all(
                b"HTTP/1.1 307 Moved\r\nLocation: /elsewhere\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });
    let app = configure(PardakhtServiceProvider::new().gateway(Moved(url))).create();
    app.scope(async || assert_eq!(start(order("moved")).await.unwrap().token, "307"))
        .await;
    assert_eq!(requests.load(Ordering::SeqCst), 1);
}

#[laravel::test]
async fn a_gateway_without_an_address() {
    let app = configure(PardakhtServiceProvider::new().gateway(InPlace)).create();
    app.scope(async || {
        let payment = start(order("in_place")).await.unwrap();
        assert_eq!((&*payment.token, &*payment.redirect_url), ("t-1", ""));
    })
    .await;
}

#[laravel::test]
async fn available_gateways() {
    let torobpay = TorobPay {
        client_id: "c".into(),
        client_secret: "s".into(),
        username: "u".into(),
        password: "p".into(),
        ..Default::default()
    };
    let app = configure(PardakhtServiceProvider::new().gateway(zarinpal()).gateway(torobpay)).create();
    app.scope(async || {
        let http = client::fake()
            .with("*/oauth/token", json!({ "access_token": "T" }))
            .with(
                "*/eligible*",
                json!({ "successful": true, "response": { "eligible": true, "title_message": "۴ قسط" } }),
            );
        let both = available(Money::toman(250_000)).await.unwrap();
        assert_eq!([&*both[0].name, &both[1].name], ["zarinpal", "torobpay"]);
        assert_eq!(both[1].kind, Kind::PayLater);
        assert_eq!(both[1].note.as_ref().unwrap().title, "۴ قسط");
        assert_eq!(available(Money::toman(5_000)).await.unwrap().len(), 1);

        drop(http);
        let _http = client::fake().with("*", client::failed_connection());
        assert_eq!(available(Money::toman(250_000)).await.unwrap().len(), 1);
    })
    .await;
}

#[laravel::test(app = create)]
async fn a_second_callback_does_not_ask_again(_app: Application) {
    let http = client::fake().with("*", json!({ "data": { "code": 100, "ref_id": 7 } }));
    let payment = started("zarinpal");
    let first = verify(&payment, paid()).await.unwrap();
    let second = verify(&payment, paid()).await.unwrap();
    assert!(!first.already_verified && second.already_verified);
    assert_eq!((&*first.tracking_code, &*second.tracking_code), ("7", "7"));
    assert!(verify(&first, None).await.unwrap().already_verified);
    http.assert_sent_count(1);
}

#[laravel::test]
async fn a_receipt_pays_for_one_payment() {
    let saman = Saman {
        terminal_id: "2015".into(),
        ..Default::default()
    };
    let app = configure(PardakhtServiceProvider::new().gateway(saman)).create();
    app.scope(async || {
        let answer = json!({ "ResultCode": 0, "TransactionDetail": { "OrginalAmount": 1000 } });
        let http = client::fake().with("*", answer);
        let verify = async |id: &str| {
            let payment = Payment {
                id: id.into(),
                token: format!("T{id}"),
                ..started("saman")
            };
            let callback: Callback = [("State", "OK"), ("Status", "2"), ("ResNum", id), ("RefNum", "receipt")].into();
            verify(&payment, callback).await
        };

        assert!(verify("1").await.unwrap().paid());
        assert_eq!(verify("2").await.unwrap_err().code, Code::CallbackMismatch);
        http.assert_sent_count(1);
    })
    .await;
}

#[laravel::test(app = create)]
async fn two_callbacks_at_once_wait_for_each_other(_app: Application) {
    let http = client::fake().with("*", json!({ "data": { "code": 100, "ref_id": 7 } }));
    let payment = started("zarinpal");
    let (first, second) = tokio::join!(verify(&payment, paid()), verify(&payment, paid()));
    let already = [first.unwrap().already_verified, second.unwrap().already_verified];
    assert_eq!(already.iter().filter(|already| **already).count(), 1);
    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn a_customer_who_leaves_does_not_stop_the_request(_app: Application) {
    let http = client::fake().with("*", json!({ "data": { "code": 100, "ref_id": 7 } }));
    let payment = started("zarinpal");
    tokio::select! {
        biased;
        _ = verify(&payment, paid()) => panic!("it ended before the customer left"),
        () = std::future::ready(()) => {}
    }
    let after = verify(&payment, paid()).await.unwrap();
    assert!(after.already_verified);
    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn events(_app: Application) {
    let events = event::fake();
    let payment = start(order("fake")).await.unwrap();
    verify(&payment, None).await.unwrap();
    let error = reverse(&payment).await.unwrap_err();
    assert_eq!(error.code, Code::Unsupported);

    events.assert_dispatched_where::<OperationFinished>(|event| {
        event.operation == Operation::Verify && event.error.is_none() && event.payment.status == Status::Paid
    });
    events.assert_dispatched_where::<OperationFinished>(|event| {
        event.operation == Operation::Reverse && event.error.as_ref().is_some_and(|e| e.code == Code::Unsupported)
    });
}

#[laravel::test]
async fn the_page_that_posts_the_customer_to_a_bank() {
    let mut payment = started("zarinpal");
    payment.redirect_url = "https://bank.test/pay".into();
    assert_eq!(redirect(&payment).headers()["location"], "https://bank.test/pay");

    payment.redirect_fields = [("RefId".to_owned(), "\"><script>".to_owned())].into();
    let body = std::mem::take(redirect(&payment).body_mut());
    let page = to_bytes(body, 10_000).await.unwrap();
    let page = std::str::from_utf8(&page).unwrap();
    assert!(page.contains(r#"action="https://bank.test/pay""#));
    assert!(page.contains(r#"value="&quot;&gt;&lt;script&gt;""#));
}

#[laravel::test]
async fn a_provider_that_is_wrong() {
    async fn error(provider: PardakhtServiceProvider, env: &[(&'static str, &'static str)]) -> String {
        match configure(provider).with_envs(env.iter().copied()).try_create() {
            Ok(app) => format!("{:#}", app.boot().await.unwrap_err()),
            Err(error) => format!("{error:#}"),
        }
    }
    let new = PardakhtServiceProvider::new;
    assert!(error(new(), &[]).await.contains("needs a gateway"));
    let twice = new().gateway(zarinpal()).gateway(zarinpal());
    assert!(
        error(twice, &[])
            .await
            .contains("two gateways have the name `zarinpal`")
    );
    let fake = new().gateway(Fake::default());
    assert!(
        error(fake, &[("APP_ENV", "production")])
            .await
            .contains("not for production")
    );
    let other = new().gateway(zarinpal());
    assert!(error(other, &[("PARDAKHT_GATEWAY", "x")]).await.contains("`x`"));
    let half = new().gateway(Jibit {
        api_key: "only this".into(),
        ..Default::default()
    });
    assert!(error(half, &[]).await.contains("JIBIT_SECRET_KEY"));
}

#[laravel::test(app = create)]
async fn failures(_app: Application) {
    let error = verify(&started("broken"), None).await.unwrap_err();
    assert_eq!((error.code, error.status), (Code::VerifyExpired, Some(Status::Failed)));
    assert_eq!(error.payment.unwrap().status, Status::Failed);

    let error = start(order("zibal")).await.unwrap_err();
    assert_eq!(
        (error.code, &*error.bank_message),
        (Code::Unsupported, "no active gateway has this name")
    );

    let http = client::fake().with("*", client::response().status(502).body("<html>"));
    let error = verify(&started("zarinpal"), paid()).await.unwrap_err();
    assert_eq!((error.code, error.status), (Code::GatewayError, Some(Status::Unknown)));
    assert_eq!(error.bank_code, "HTTP 502");
    http.assert_sent_count(1);
}
