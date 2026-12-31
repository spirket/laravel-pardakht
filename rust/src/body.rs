use serde_json::{Number, Value};

/// JSON whose types can't be trusted: gateways write the same number with and without quotes, and
/// an empty object as a list. What is missing reads as empty.
#[derive(Clone, Debug, Default)]
pub struct Body(pub(crate) Value);

impl Body {
    /// Reads JSON. Anything else is an empty body.
    pub fn parse(json: impl AsRef<[u8]>) -> Self {
        Self(serde_json::from_slice(json.as_ref()).unwrap_or_default())
    }

    /// The value under these keys.
    pub fn at<const N: usize>(&self, keys: [&str; N]) -> Self {
        Self(self.value(&keys).cloned().unwrap_or_default())
    }

    /// The text or number under these keys.
    pub fn text<const N: usize>(&self, keys: [&str; N]) -> String {
        match self.value(&keys) {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Number(number)) => whole(number),
            _ => String::new(),
        }
    }

    /// The number under these keys, without its decimals.
    pub fn int<const N: usize>(&self, keys: [&str; N]) -> i64 {
        let text = self.text(keys);

        text.split('.').next().and_then(|whole| whole.parse().ok()).unwrap_or(0)
    }

    /// Whether the value under these keys is true.
    pub fn is_true<const N: usize>(&self, keys: [&str; N]) -> bool {
        self.value(&keys) == Some(&Value::Bool(true))
    }

    /// Whether there is a value under these keys, also an empty list.
    pub fn has<const N: usize>(&self, keys: [&str; N]) -> bool {
        self.value(&keys).is_some_and(|value| !value.is_null())
    }

    /// Whether the value under these keys is a list, also an empty one.
    pub fn is_list<const N: usize>(&self, keys: [&str; N]) -> bool {
        self.value(&keys).is_some_and(Value::is_array)
    }

    /// The values of the list under these keys.
    pub fn list<const N: usize>(&self, keys: [&str; N]) -> Vec<Self> {
        match self.value(&keys) {
            Some(Value::Array(values)) => values.iter().cloned().map(Self).collect(),
            _ => Vec::new(),
        }
    }

    fn value(&self, keys: &[&str]) -> Option<&Value> {
        keys.iter().try_fold(&self.0, |value, key| value.get(key))
    }
}

/// Writes a number such as `100.0` or `2.5E7`, as some services do, without its decimals and
/// exponent when it has none left. Any other number stays as it is.
fn whole(number: &Number) -> String {
    match number.as_f64() {
        Some(float) if number.is_f64() && float.fract() == 0.0 && float.abs() < 1e15 => format!("{float:.0}"),
        _ => number.to_string(),
    }
}
