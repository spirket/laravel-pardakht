use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::Application;
use laravel::http::client::{self, FakeHandler, Request};
use laravel_pardakht::gateways::{AqayePardakht, Jibit};
use laravel_pardakht::{
    Code, Money, PardakhtServiceProvider, Payment, Payout, Refund, Status, refund, refund_status, send_payout,
};
use serde_json::{Value, json};

fn create() -> Application {
    let jibit = Jibit {
        api_key: "k".into(),
        secret_key: "s".into(),
        ..Default::default()
    };
    let aqaye = AqayePardakht {
        pin: "p".into(),
        account: "a".into(),
        code: "c".into(),
        ..Default::default()
    };
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(PardakhtServiceProvider::new().gateway(jibit).gateway(aqaye));
        })
        .create()
}

fn paid() -> Payment {
    Payment {
        id: "1".into(),
        gateway: "jibit".into(),
        status: Status::Paid,
        amount: Money::rial(1_000_000),
        token: "3301".into(),
        ..Default::default()
    }
}

fn half() -> Refund {
    Refund {
        id: "r1".into(),
        amount: Money::rial(500_000),
        ..Default::default()
    }
}

/// Jibit whose refunds get these answers. None is a lost one.
fn jibit(answers: Vec<Option<(u16, Value)>>) -> (client::HttpFake, Arc<AtomicUsize>) {
    let sent = Arc::new(AtomicUsize::new(0));
    let counted = sent.clone();
    let http = client::fake()
        .with("*/tokens", json!({ "accessToken": "T" }))
        .with("*/refunds/*", json!({ "transfers": [] }))
        .with("*/purchases/refund", move |_: &Request| -> FakeHandler {
            let n = counted.fetch_add(1, Ordering::SeqCst);
            match &answers[n.min(answers.len() - 1)] {
                Some((status, body)) => client::response().status(*status).json(body.clone()).into(),
                None => client::failed_connection(),
            }
        });

    (http, sent)
}

fn taken() -> Option<(u16, Value)> {
    Some((200, json!({ "transferId": "tr-1" })))
}

#[laravel::test]
async fn a_refund_is_sent_once() {
    create()
        .scope(async || {
            let (_http, sent) = jibit(vec![taken()]);
            let payment = paid();
            let (one, two, three) = tokio::join!(
                refund(&payment, half()),
                refund(&payment, half()),
                refund(&payment, half())
            );
            for refund in [one, two, three] {
                let refund = refund.unwrap();
                assert_eq!((refund.status, &*refund.tracking_code), (Status::RefundPending, "tr-1"));
            }
            assert_eq!(sent.load(Ordering::SeqCst), 1);

            let mut other = half();
            other.amount = Money::rial(1000);
            let error = refund(&payment, other.clone()).await.unwrap_err();
            assert_eq!(
                (error.code, error.status),
                (Code::DuplicateOrder, Some(Status::Unknown))
            );
            other.id = "r2".into();
            refund(&payment, other).await.unwrap();
            assert_eq!(sent.load(Ordering::SeqCst), 2);
        })
        .await;
}

#[laravel::test]
async fn a_lost_refund_goes_again_only_when_it_did_not_arrive() {
    create()
        .scope(async || {
            let (_http, sent) = jibit(vec![None, taken()]);
            for _ in 0..2 {
                let error = refund(&paid(), half()).await.unwrap_err();
                assert_eq!((error.code, error.status), (Code::UnknownResult, Some(Status::Unknown)));
            }
            assert_eq!(sent.load(Ordering::SeqCst), 1);
            let error = refund_status(&paid(), half()).await.unwrap_err();
            assert_eq!(error.code, Code::RefundNotFound);
            refund(&paid(), half()).await.unwrap();
            assert_eq!(sent.load(Ordering::SeqCst), 2);
        })
        .await;
}

#[laravel::test]
async fn a_refused_refund_can_go_again() {
    create()
        .scope(async || {
            let refused = json!({ "errors": [{ "code": "balances.not_enough" }] });
            let (_http, sent) = jibit(vec![Some((400, refused)), taken()]);
            let error = refund(&paid(), half()).await.unwrap_err();
            assert_eq!((error.code, error.status), (Code::RefundFailed, Some(Status::Failed)));
            refund(&paid(), half()).await.unwrap();
            assert_eq!(sent.load(Ordering::SeqCst), 2);
        })
        .await;
}

#[laravel::test]
async fn a_payout_is_sent_once() {
    create()
        .scope(async || {
            let sent = Arc::new(AtomicUsize::new(0));
            let counted = sent.clone();
            let _http = client::fake().with("*", move |_: &Request| -> FakeHandler {
                counted.fetch_add(1, Ordering::SeqCst);
                client::failed_connection()
            });
            let payout = Payout {
                id: "p1".into(),
                gateway: "aqayepardakht".into(),
                amount: Money::toman(1000),
                iban: "IR820540102680020817909002".into(),
                ..Default::default()
            };
            let (one, two) = tokio::join!(send_payout(payout.clone()), send_payout(payout.clone()));
            for error in [one.unwrap_err(), two.unwrap_err()] {
                assert_eq!((error.code, error.status), (Code::UnknownResult, Some(Status::Unknown)));
            }
            assert_eq!(sent.load(Ordering::SeqCst), 1);
        })
        .await;
}
