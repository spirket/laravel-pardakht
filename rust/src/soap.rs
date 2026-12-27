use std::fmt::Write as _;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use crate::Body;

/// A call to one of the banks' older services. The answer is read like JSON: each element that has
/// only text is a field, by its name.
#[derive(Clone, Debug, Default)]
pub struct Soap {
    /// The namespace of the service.
    pub namespace: &'static str,
    /// The method.
    pub method: &'static str,
    /// The element around the fields, which the .NET services have.
    pub wrapper: &'static str,
    /// The names and values, in the order of the service's WSDL.
    pub fields: Vec<(&'static str, String)>,
}

static LEAF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<(?:[\w.-]+:)?([\w.-]+)(?:\s[^>]*)?>([^<]*)</").expect("the pattern should be valid")
});

impl Soap {
    /// What a .NET service finds the method by. The others want it empty.
    pub(crate) fn action(&self) -> String {
        if self.wrapper.is_empty() {
            return "\"\"".to_owned();
        }

        format!("\"{}/{}\"", self.namespace, self.method)
    }

    pub(crate) fn xml(&self) -> String {
        let Self {
            namespace,
            method,
            wrapper,
            ..
        } = self;
        let mut fields = String::new();
        for (name, value) in &self.fields {
            let _ = write!(fields, "<{name}>{}</{name}>", escape(value));
        }
        let call = if wrapper.is_empty() {
            format!(r#"<m:{method} xmlns:m="{namespace}">{fields}</m:{method}>"#)
        } else {
            format!(r#"<{method} xmlns="{namespace}"><{wrapper}>{fields}</{wrapper}></{method}>"#)
        };

        format!(
            r#"<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body>{call}</soap:Body></soap:Envelope>"#
        )
    }

    /// The elements that have only text.
    pub(crate) fn leaves(xml: &str) -> Body {
        let fields: Map<_, _> = LEAF
            .captures_iter(xml)
            .map(|leaf| (leaf[1].to_owned(), Value::String(unescape(&leaf[2]).trim().to_owned())))
            .collect();

        Body(if fields.is_empty() {
            Value::Null
        } else {
            Value::Object(fields)
        })
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}
