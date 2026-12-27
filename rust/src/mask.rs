//! Hides secrets, and what tells who the customer is, before anything goes to a log.

use std::sync::LazyLock;

use regex::{Captures, Regex};
use serde_json::Value;

/// The parts of field names whose values never go to a log.
static SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)token|pass|secret|authorization|(?:^|_)api$|api_?key|(?:merchant|terminal)$|(?:merchant|terminal|acceptor)_?(?:id|code|number|user)|login_?account|^tid$|^pin$|^auth$|^wid$|^account$|^sign$|ticket|address|postal|national|mail|mobile|phone|cell|identity|image|fida|signature|ancestor_?name|company_?(?:id|title)|family_?id|identification|unique_?code|register_?num|fax|(?:^|full_?|payer_?|first_?|last_?|father_?|holder_?)name$|owner$|iban|sheba|birth|street|avenue|parish|house_?no|(?:account|deposit)_?number|pan$|card_?(?:no|num(?:ber)?|hash)?$|^cid$|^value$")
        .expect("the pattern should be valid")
});

static DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new("[0-9]+").expect("the pattern should be valid"));

/// Hides the middle of the IBANs, and card and mobile numbers, in text.
pub fn text(text: &str) -> String {
    DIGITS
        .replace_all(text, |run: &Captures<'_>| {
            let run = &run[0];
            let n = run.len();
            if n == 24 {
                format!("{}******{}", &run[..2], &run[20..])
            } else if n == 16 {
                format!("{}******{}", &run[..6], &run[12..])
            } else if (n == 11 && run.starts_with("09")) || (n == 12 && run.starts_with("989")) {
                format!("{}***{}", &run[..n - 7], &run[n - 4..])
            } else {
                run.to_owned()
            }
        })
        .into_owned()
}

pub fn field(name: &str, value: &str) -> String {
    let masked = text(value);
    let postal_code = name == "code" && value.len() == 10 && value.bytes().all(|digit| digit.is_ascii_digit());
    if masked == value && !value.is_empty() && (postal_code || SECRET.is_match(name)) {
        "***".to_owned()
    } else {
        masked
    }
}

pub fn json(value: Value) -> Value {
    named("", value)
}

fn named(name: &str, value: Value) -> Value {
    match value {
        Value::Object(mut fields) => {
            if fields.contains_key("account") && fields.contains_key("code") {
                fields["code"] = "***".into(); // the secret of Aqaye Pardakht
            }
            fields
                .into_iter()
                .map(|(name, value)| {
                    let value = named(&name, value);
                    (name, value)
                })
                .collect()
        }
        Value::Array(values) => values.into_iter().map(|value| named(name, value)).collect(),
        Value::String(text) => Value::String(field(name, &text)),
        Value::Number(number) => {
            let plain = number.to_string();
            let masked = field(name, &plain);
            if masked == plain {
                Value::Number(number)
            } else {
                Value::String(masked)
            }
        }
        other => other,
    }
}

pub fn form<'a>(fields: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let fields: Vec<_> = fields
        .into_iter()
        .map(|(name, value)| format!("{name}={}", field(name, value)))
        .collect();

    fields.join("&")
}

pub fn url(address: &str) -> String {
    let Some((base, query)) = address.split_once('?') else {
        return text(address);
    };
    let fields: Vec<_> = form_urlencoded::parse(query.as_bytes()).collect();

    format!(
        "{}?{}",
        text(base),
        form(fields.iter().map(|(name, value)| (&**name, &**value)))
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn who_pays_is_masked() {
        let sent = json!({
            "allowedCards": ["6037991234561234"], "card_hash": "3BF0", "cid": "3BF0", "nationalCode": "0012345679",
            "more": [{ "key": "nationalId", "value": "0012345679" }],
        });
        let masked = json!({
            "allowedCards": ["603799******1234"], "card_hash": "***", "cid": "***", "nationalCode": "***",
            "more": [{ "key": "nationalId", "value": "***" }],
        });
        assert_eq!(super::json(sent), masked);
    }
}
