use serde_json::Value;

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
            Some(Value::Number(number)) => number.to_string(),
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
