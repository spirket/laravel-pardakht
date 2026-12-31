//! The gateways. Each one takes the settings that are empty from the environment, from variables
//! that start with its name.

mod aqayepardakht;
mod asanpardakht;
mod azki;
mod bajet;
mod bitpay;
mod digipay;
mod etebarino;
mod fake;
mod irandargah;
mod irankish;
mod jibit;
mod mellat;
mod nextpay;
mod novinopay;
mod parsian;
mod parspal;
mod pasargad;
mod payfa;
mod payping;
mod paystar;
mod sadad;
mod saman;
mod sepal;
mod sepehr;
mod sepordeh;
mod shepa;
mod snapppay;
mod tara;
mod torobpay;
mod vandar;
mod vibe;
mod zarinpal;
mod zibal;

use laravel::time::SignedDuration;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

pub use aqayepardakht::AqayePardakht;
pub use asanpardakht::AsanPardakht;
pub use azki::Azki;
pub use bajet::Bajet;
pub use bitpay::BitPay;
pub use digipay::Digipay;
pub use etebarino::Etebarino;
pub use fake::Fake;
pub use irandargah::IranDargah;
pub use irankish::IranKish;
pub use jibit::Jibit;
pub use mellat::Mellat;
pub use nextpay::NextPay;
pub use novinopay::NovinoPay;
pub use parsian::Parsian;
pub use parspal::ParsPal;
pub use pasargad::Pasargad;
pub use payfa::Payfa;
pub use payping::PayPing;
pub use paystar::PayStar;
pub use sadad::Sadad;
pub use saman::Saman;
pub use sepal::Sepal;
pub use sepehr::Sepehr;
pub use sepordeh::Sepordeh;
pub use shepa::Shepa;
pub use snapppay::SnappPay;
pub use tara::Tara;
pub use torobpay::TorobPay;
pub use vandar::Vandar;
pub use vibe::Vibe;
pub use zarinpal::Zarinpal;
pub use zibal::Zibal;

use crate::{Body, Code, Error, Gateway, Money, Payment, Result, Status};

macro_rules! drivers {
    ($($driver:literal: $gateway:ident,)*) => {
        /// The gateway that an account names as its driver, with the account's name.
        pub(crate) fn open(driver: &str, name: &str) -> Option<Box<dyn Gateway>> {
            Some(match driver {
                $($driver => Box::new($gateway { name: name.to_owned(), ..Default::default() }),)*
                _ => return None,
            })
        }
    };
}

drivers! {
    "aqayepardakht": AqayePardakht,
    "asanpardakht": AsanPardakht,
    "azki": Azki,
    "bajet": Bajet,
    "bitpay": BitPay,
    "digipay": Digipay,
    "etebarino": Etebarino,
    "fake": Fake,
    "irandargah": IranDargah,
    "irankish": IranKish,
    "jibit": Jibit,
    "mellat": Mellat,
    "nextpay": NextPay,
    "novinopay": NovinoPay,
    "parsian": Parsian,
    "parspal": ParsPal,
    "pasargad": Pasargad,
    "payfa": Payfa,
    "payping": PayPing,
    "paystar": PayStar,
    "sadad": Sadad,
    "saman": Saman,
    "sepal": Sepal,
    "sepehr": Sepehr,
    "sepordeh": Sepordeh,
    "shepa": Shepa,
    "snapppay": SnappPay,
    "tara": Tara,
    "torobpay": TorobPay,
    "vandar": Vandar,
    "vibe": Vibe,
    "zarinpal": Zarinpal,
    "zibal": Zibal,
}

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

/// An order's ID for a bank that takes only numbers: the ID itself when it is a number of up to 15
/// digits, or 15 digits made from it.
fn number(id: &str) -> i64 {
    match id.parse::<i64>() {
        Ok(number) if id.len() <= 15 && number >= 0 && number.to_string() == id => number,
        _ => {
            let hash = Sha256::digest(id);
            let start = hash.iter().take(8).fold(0_u64, |sum, byte| sum << 8 | u64::from(*byte));

            100_000_000_000_000 + i64::try_from((start >> 4) % 900_000_000_000_000).unwrap_or_default()
        }
    }
}

/// Where money stands that the gateway moved in several parts, because banks have a limit for one
/// transfer. When only some of them arrived, a person must look.
fn together(parts: &[Status]) -> Result<Status> {
    let unknown = |message: &str| {
        let mut error = Error::new(Code::UnknownResult, "", message);
        error.status = Some(Status::Unknown);
        Err(error)
    };
    let all = |status| parts.iter().all(|part| *part == status);

    if parts.is_empty() || parts.contains(&Status::Unknown) {
        unknown("the gateway doesn't tell where the money is")
    } else if parts.contains(&Status::Pending) {
        Ok(Status::Pending)
    } else if all(Status::Paid) {
        Ok(Status::Paid)
    } else if parts.contains(&Status::Paid) {
        unknown("only a part of the money arrived")
    } else if all(Status::Canceled) {
        Ok(Status::Canceled)
    } else {
        Ok(Status::Failed)
    }
}

/// The name of an account's owner.
fn owner(owner: &Body) -> String {
    let name = format!("{} {}", owner.text(["firstName"]), owner.text(["lastName"]));

    name.trim().to_owned()
}

/// The texts that are not empty, with commas.
fn joined(texts: impl Iterator<Item = String>) -> String {
    texts.filter(|text| !text.is_empty()).collect::<Vec<_>>().join(",")
}

/// The time that the banks write without a zone. Iran has no summer time.
fn tehran(format: &str) -> String {
    (laravel::now() + SignedDuration::from_mins(210))
        .strftime(format)
        .to_string()
}

/// The bytes of hex digits, or nothing for other text.
fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<_>> = text.chars().map(|digit| digit.to_digit(16)).collect();
    let bytes = digits?;

    bytes
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => u8::try_from(high << 4 | low).ok(),
            _ => None,
        })
        .collect()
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

/// Makes sure that the gateway has the payment with its own amount, before the money is taken.
/// `taken` says that an earlier verify took it. An answer without an amount doesn't tell that the
/// payment failed.
fn same_amount(rials: i64, payment: &Payment, taken: bool) -> Result<()> {
    if rials <= 0 {
        return Err(Error::new(Code::UnknownError, "", "the answer has no amount"));
    }
    if taken {
        return payment.took(Money::rial(rials));
    }
    if rials == payment.amount.rials() {
        return Ok(());
    }

    Err(Error::new(
        Code::AmountMismatch,
        "",
        format!("the payment is of {rials}"),
    ))
}
