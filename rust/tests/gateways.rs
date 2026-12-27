//! Runs the files of `testdata`, which Go, Rust, and PHP all pass.

use std::fmt::Debug;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::{self, FakeHandler, HttpFake, Request};
use laravel_pardakht::gateways::{
    AqayePardakht, AsanPardakht, Azki, Bajet, BitPay, Digipay, Etebarino, IranDargah, IranKish, Jibit, Mellat, NextPay,
    NovinoPay, ParsPal, Parsian, Pasargad, PayPing, PayStar, Payfa, Sadad, Saman, Sepal, Sepehr, Sepordeh, Shepa,
    SnappPay, Tara, TorobPay, Vandar, Vibe, Zarinpal, Zibal,
};
use laravel_pardakht::{
    Callback, Customer, Delivery, Item, ItemKind, Money, Order, PardakhtServiceProvider, Payer, Payment, Payout,
    Person, Refund, Result, account_of, address_of, balance_of, cancel_payout, company_of, deliver, foreigner_of,
    identity_of, match_person, payout_status, photos_of, refund, refund_status, reverse, send_payout, settle,
    signers_of, start, status, update, verify,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

macro_rules! suites {
    ($($name:ident: $gateway:ident,)*) => {
        $(
            #[laravel::test]
            async fn $name() {
                let suite = include_str!(concat!("../testdata/", stringify!($name), ".json"));
                run(suite, || PardakhtServiceProvider::new().gateway($gateway::default())).await;
            }
        )*
    };
}

suites! {
    aqayepardakht: AqayePardakht,
    aqayepardakht_account: AqayePardakht,
    asanpardakht: AsanPardakht,
    azki: Azki,
    bajet: Bajet,
    bitpay: BitPay,
    digipay: Digipay,
    etebarino: Etebarino,
    irandargah: IranDargah,
    irankish: IranKish,
    jibit: Jibit,
    jibit_inquiry: Jibit,
    jibit_payout: Jibit,
    mellat: Mellat,
    nextpay: NextPay,
    nextpay_services: NextPay,
    novinopay: NovinoPay,
    parsian: Parsian,
    parspal: ParsPal,
    pasargad: Pasargad,
    payfa: Payfa,
    payping: PayPing,
    paystar: PayStar,
    sadad: Sadad,
    saman: Saman,
    sepal: Sepal,
    sepehr: Sepehr,
    sepordeh: Sepordeh,
    shepa: Shepa,
    snapppay: SnappPay,
    tara: Tara,
    torobpay: TorobPay,
    vandar: Vandar,
    vandar_business: Vandar,
    vibe: Vibe,
    zarinpal: Zarinpal,
    zibal: Zibal,
}

async fn run(suite: &str, provider: fn() -> PardakhtServiceProvider) {
    let suite: Value = serde_json::from_str(suite).unwrap();
    for case in suite["cases"].as_array().unwrap() {
        let env = suite["env"].as_object().unwrap();
        let app = application(env.iter().map(|(name, value)| (name.as_str(), string(value))))
            .with_providers(|providers| {
                providers.add(provider());
            })
            .create();
        println!("{}: {}", suite["gateway"], case["name"]);
        app.scope(async || check(&suite, case).await).await;
    }
}

fn application<'a>(env: impl Iterator<Item = (&'a str, String)>) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(env)
}

async fn check(suite: &Value, case: &Value) {
    let mut payment = suite["payment"].clone();
    for (name, value) in case["payment"].as_object().into_iter().flatten() {
        payment[name] = value.clone();
    }
    let payment: Payment = serde_json::from_value(payment).unwrap();
    let callback = callback(case.get("callback").unwrap_or(&suite["callback"]));
    let expected = case["http"].as_array().cloned().unwrap_or_default();
    let has_login = case["no_login"] != true && suite["login"].is_object();
    let login = has_login.then(|| suite["login"].clone());

    let mut logins = 0;
    if case["cached_login"] == true {
        // Another request filled the cache with a token that has ended.
        let answer = json!({ "url": expected[0]["url"], "answer": { "result": { "status": 9004 } } });
        let http = answers(vec![answer], login.clone());
        verify(&payment, callback.clone()).await.unwrap_err();
        logins += http.sent().len() - 1;
    }

    let http = answers(expected.clone(), login.clone());
    let result = act(case, suite, &payment, callback).await;

    let is_login = |request: &Request| login.as_ref().is_some_and(|login| request.url() == login["url"]);
    let sent = http.sent();
    logins += sent.iter().filter(|request| is_login(request)).count();
    let sent: Vec<_> = sent.iter().filter(|request| !is_login(request)).collect();
    let urls: Vec<_> = sent.iter().map(|request| request.url()).collect();
    assert_eq!(sent.len(), expected.len(), "sent {urls:?}");
    for (request, expected) in sent.iter().zip(&expected) {
        assert_eq!(request.method().as_str(), expected["method"].as_str().unwrap_or("POST"));
        assert_eq!(request.url(), expected["url"]);
        for (name, value) in expected["headers"].as_object().into_iter().flatten() {
            assert_eq!(request.header(name), value.as_str(), "header {name}");
        }
        contains(&expected["sent"], &request.data(), "sent");
        let text = expected["sent_text"].as_str().unwrap_or_default();
        let body = String::from_utf8_lossy(request.body());
        assert!(body.contains(text), "sent {body}, expected {text}");
    }
    if case["cached_login"] == true {
        assert_eq!(logins, 2);
    }

    let result = match (result, case.get("error")) {
        (Ok(result), None) => result,
        (Err(error), Some(expected)) => {
            let got = json!({
                "code": error.code,
                "status": error.status,
                "bank_code": error.bank_code,
                "bank_message": error.bank_message,
            });
            contains(expected, &got, "error");
            assert_eq!(suite["gateway"], error.gateway);
            assert_eq!(case["operation"], error.operation.unwrap().as_str());
            let result = match (&error.refund, &error.payout, &error.payment) {
                (Some(refund), ..) => json!(refund),
                (_, Some(payout), _) => json!(payout),
                (.., payment) => json!(payment),
            };
            assert_eq!(json!(error.status), result["status"]);
            result
        }
        (Ok(result), Some(_)) => panic!("no error, but {result}"),
        (Err(error), None) => panic!("{error}"),
    };
    contains(&case["expect"], &result, "result");
}

/// Answers the login, and then the requests in their order.
fn answers(expected: Vec<Value>, login: Option<Value>) -> HttpFake {
    let next = AtomicUsize::new(0);

    client::fake().with("*", move |request: &Request| -> FakeHandler {
        if let Some(login) = login.as_ref().filter(|login| request.url() == login["url"]) {
            return login["answer"].clone().into();
        }
        let Some(expected) = expected.get(next.fetch_add(1, Ordering::SeqCst)) else {
            return client::failed_connection();
        };
        if expected["lost"] == true {
            return client::failed_connection();
        }
        let status = u16::try_from(expected["http_status"].as_u64().unwrap_or(200)).unwrap();
        let mut response = client::response().status(status);
        for (name, value) in expected["answer_headers"].as_object().into_iter().flatten() {
            response = response.header(name, value.as_str().unwrap());
        }

        match &expected["answer"] {
            Value::String(text) => response.body(text.clone()).into(),
            answer => response.json(answer).into(),
        }
    })
}

async fn act(case: &Value, suite: &Value, payment: &Payment, callback: Option<Callback>) -> Result<Value> {
    let asked: Refund = serde_json::from_value(case["refund"].clone()).unwrap_or_default();
    let mut payout: Payout = serde_json::from_value(case["payout"].clone()).unwrap_or_default();
    let gateway = suite["gateway"].as_str().unwrap();
    gateway.clone_into(&mut payout.gateway);
    payout.extra = serde_json::from_value(case["payout_extra"].clone()).unwrap_or_default();
    let ask = |name: &str| string(&case["ask"][name]);

    Ok(match case["operation"].as_str().unwrap() {
        "start" => json!(start(order(case.get("order").unwrap_or(&suite["order"]))).await?),
        "verify" => json!(verify(payment, callback).await?),
        "settle" => json!(settle(payment).await?),
        "reverse" => json!(reverse(payment).await?),
        "status" => json!(status(payment).await?),
        "update" => json!(update(payment, order(&case["order"])).await?),
        "refund" => json!(refund(payment, asked).await?),
        "refund_status" => json!(refund_status(payment, asked).await?),
        "deliver" => {
            let products = case["delivery"]["products"].as_array();
            let delivery = Delivery {
                invoice: string(&case["delivery"]["invoice"]),
                at: UNIX_EPOCH + Duration::from_secs(case["delivery"]["at"].as_u64().unwrap()),
                products: products.into_iter().flatten().map(string).collect(),
            };
            deliver(payment, delivery).await?;
            json!(payment)
        }
        "account" => kept(account_of(gateway, &ask("card_or_iban")).await?),
        "match" => {
            let person = Person {
                national_code: ask("national_code"),
                mobile: ask("mobile"),
                card: ask("card"),
                iban: ask("iban"),
                birth_date: ask("birth_date"),
                first_name: ask("first_name"),
                last_name: ask("last_name"),
                company_id: ask("company_id"),
            };
            kept(match_person(gateway, person).await?)
        }
        "identity" => kept(identity_of(gateway, &ask("national_code"), &ask("birth_date")).await?),
        "address" => kept(address_of(gateway, &ask("postal_code")).await?),
        "photos" => kept(photos_of(gateway, &ask("national_code"), &ask("birth_date")).await?),
        "foreigner" => kept(foreigner_of(gateway, &ask("fida")).await?),
        "company" => kept(company_of(gateway, &ask("national_id")).await?),
        "signers" => kept(signers_of(gateway, &ask("national_id")).await?),
        "balance" => json!({ "balance": balance_of(gateway).await? }),
        "payout" => json!(send_payout(payout).await?),
        "payout_status" => json!(payout_status(&payout).await?),
        "cancel_payout" => json!(cancel_payout(&payout).await?),
        other => panic!("no operation {other}"),
    })
}

/// The answer as JSON, from which it must come back the same.
fn kept<T: Serialize + DeserializeOwned + PartialEq + Debug>(answer: T) -> Value {
    let json = json!(answer);
    assert_eq!(serde_json::from_value::<T>(json.clone()).unwrap(), answer);

    json
}

fn callback(fields: &Value) -> Option<Callback> {
    fields
        .as_object()
        .map(|fields| fields.iter().map(|(name, value)| (name, string(value))).collect())
}

fn order(data: &Value) -> Order {
    let text = |name: &str| string(&data[name]);
    let money = |value: &Value| Money::rial(value.as_i64().unwrap_or(0));
    let customer = |name: &str| string(&data["customer"][name]);

    Order {
        id: data["id"].as_str().unwrap_or("1").to_owned(),
        amount: money(&data["amount"]),
        callback_url: text("callback_url"),
        description: text("description"),
        customer: Customer {
            name: customer("name"),
            mobile: customer("mobile"),
            email: customer("email"),
            province: customer("province"),
            city: customer("city"),
            address: customer("address"),
            postal_code: customer("postal_code"),
        },
        items: data["items"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|item| Item {
                id: string(&item["id"]),
                name: string(&item["name"]),
                price: money(&item["price"]),
                count: item["count"].as_i64().unwrap(),
                category: string(&item["category"]),
                brand: string(&item["brand"]),
                kind: match item["kind"].as_i64() {
                    Some(1) => ItemKind::Consumable,
                    Some(2) => ItemKind::Service,
                    Some(3) => ItemKind::SemiDurable,
                    _ => ItemKind::Durable,
                },
            })
            .collect(),
        payer: Payer {
            national_code: string(&data["payer"]["national_code"]),
            mobile: string(&data["payer"]["mobile"]),
            cards: data["payer"]["cards"]
                .as_array()
                .into_iter()
                .flatten()
                .map(string)
                .collect(),
        },
        discount: money(&data["discount"]),
        tax: money(&data["tax"]),
        shipping: money(&data["shipping"]),
        ..Order::default()
    }
}

fn string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Checks that `got` has all of `want`.
fn contains(want: &Value, got: &Value, path: &str) {
    match want {
        Value::Null if path.split('.').count() == 1 => {}
        Value::Object(fields) => {
            for (name, value) in fields {
                contains(value, &got[name], &format!("{path}.{name}"));
            }
        }
        Value::Array(values) => {
            for (index, value) in values.iter().enumerate() {
                contains(value, &got[index], &format!("{path}.{index}"));
            }
        }
        _ => assert_eq!(want, got, "{path}"),
    }
}

/// The crate has its own copies, because Cargo packs only what is in its folder.
#[test]
fn copies_are_the_same() {
    let read = |path: String| std::fs::read_to_string(path).unwrap();
    for file in std::fs::read_dir("../testdata").unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        assert_eq!(
            read(format!("testdata/{name}")),
            read(format!("../testdata/{name}")),
            "{name}"
        );
    }
    assert_eq!(read("LICENSE".into()), read("../LICENSE".into()));
}
