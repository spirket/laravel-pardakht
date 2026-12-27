//! The gateways. Each one takes the settings that are empty from the environment, from variables
//! that start with its name.

mod aqayepardakht;
mod digipay;
mod fake;
mod jibit;
mod nextpay;
mod novinopay;
mod payping;
mod paystar;
mod saman;
mod sepal;
mod torobpay;
mod vandar;
mod zarinpal;
mod zibal;

use serde_json::{Map, Value, json};

pub use aqayepardakht::AqayePardakht;
pub use digipay::Digipay;
pub use fake::Fake;
pub use jibit::Jibit;
pub use nextpay::NextPay;
pub use novinopay::NovinoPay;
pub use payping::PayPing;
pub use paystar::PayStar;
pub use saman::Saman;
pub use sepal::Sepal;
pub use torobpay::TorobPay;
pub use vandar::Vandar;
pub use zarinpal::Zarinpal;
pub use zibal::Zibal;

use crate::{Code, Error, Payment, Result};

/// The body with the optional fields that are not empty, and then the order's own fields.
fn fields(mut body: Value, optional: &[(&str, &str)], extra: &Map<String, Value>) -> Value {
    for (name, value) in optional.iter().filter(|(_, value)| !value.is_empty()) {
        body[*name] = json!(value);
    }
    for (name, value) in extra {
        body[name] = value.clone();
    }

    body
}

/// The body as a form.
fn form(body: Value) -> Vec<(String, String)> {
    let Value::Object(fields) = body else {
        return Vec::new();
    };

    fields
        .into_iter()
        .map(|(name, value)| match value {
            Value::String(text) => (name, text),
            other => (name, other.to_string()),
        })
        .collect()
}

/// The text, or the other one when it is empty.
fn or(text: String, other: impl FnOnce() -> String) -> String {
    if text.is_empty() { other() } else { text }
}

fn encode(text: &str) -> String {
    form_urlencoded::byte_serialize(text.as_bytes()).collect()
}

/// Makes sure that the callback is of this payment, and not of another one that the customer paid
/// before.
fn same(got: &str, expected: &str, field: &str) -> Result<()> {
    if got == expected {
        return Ok(());
    }

    Err(Error::new(
        Code::CallbackMismatch,
        "",
        format!("the callback has another {field}"),
    ))
}

fn same_amount(rials: i64, payment: &Payment) -> Result<()> {
    if rials == payment.amount.rials() {
        return Ok(());
    }

    Err(Error::new(
        Code::AmountMismatch,
        "",
        format!("the payment is of {rials}"),
    ))
}
