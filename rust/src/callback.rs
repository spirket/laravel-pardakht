use std::collections::BTreeMap;

use laravel::http::Request;
use serde_json::Value;

/// What the gateway sent with the customer. What is missing reads as empty.
#[derive(Clone, Debug, Default)]
pub struct Callback(pub(crate) BTreeMap<String, String>);

impl Callback {
    /// The value of a field.
    pub fn get(&self, name: &str) -> &str {
        self.0.get(name).map_or("", String::as_str)
    }
}

/// Reads the query and the body, because some gateways post the customer back.
impl From<&Request> for Callback {
    fn from(request: &Request) -> Self {
        let body = request.content().map_or(&[][..], |body| &body[..]);
        let query = request.uri().query().unwrap_or_default().as_bytes();
        let mut fields: BTreeMap<String, String> = form_urlencoded::parse(query).into_owned().collect();
        if let Ok(Value::Object(json)) = serde_json::from_slice(body) {
            fields.extend(json.into_iter().map(|(name, value)| match value {
                Value::String(text) => (name, text),
                other => (name, other.to_string()),
            }));
        } else {
            fields.extend(form_urlencoded::parse(body).into_owned());
        }

        Self(fields)
    }
}

impl<K: Into<String>, V: Into<String>> FromIterator<(K, V)> for Callback {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(fields: I) -> Self {
        Self(
            fields
                .into_iter()
                .map(|(name, value)| (name.into(), value.into()))
                .collect(),
        )
    }
}

impl<K: Into<String>, V: Into<String>, const N: usize> From<[(K, V); N]> for Callback {
    fn from(fields: [(K, V); N]) -> Self {
        fields.into_iter().collect()
    }
}
