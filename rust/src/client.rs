use std::fmt::Write as _;
use std::ops::Deref;
use std::sync::LazyLock;
use std::time::Instant;

use laravel::cache;
use laravel::http::client::{self, reqwest};
use laravel::http::{HeaderMap, Method};
use laravel::time::ExactDuration;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::Duration;

use crate::{Body, Code, Error, Payment, Result, Soap, mask};

/// Follows no redirect, which would take the request, with its keys, to another address, and never
/// sends a request twice.
static CLIENT: LazyLock<client::Client> = LazyLock::new(|| {
    client::Client::new().configure_transport(|transport| {
        transport
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
    })
});

/// Sends the requests of the gateways, and logs them.
#[derive(Clone, Debug)]
pub struct Client {
    pub(crate) timeout: ExactDuration,
    pub(crate) log_bodies: bool,
}

/// What a [`Gateway`](crate::Gateway) sends.
#[derive(Clone, Debug)]
pub struct Request {
    method: Method,
    url: String,
    headers: Vec<(&'static str, String)>,
    basic: Option<(String, String)>,
    token: Option<String>,
    json: Option<Value>,
    form: Vec<(String, String)>,
    soap: Option<Soap>,
}

impl Request {
    /// A request without a body.
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: Method::GET,
            url: url.into(),
            headers: Vec::new(),
            basic: None,
            token: None,
            json: None,
            form: Vec::new(),
            soap: None,
        }
    }

    /// A request that takes something back. [`json`](Self::json) can add a body.
    pub fn delete(url: impl Into<String>) -> Self {
        Self {
            method: Method::DELETE,
            ..Self::get(url)
        }
    }

    /// A request that has no body until [`json`](Self::json) or [`form`](Self::form) adds one.
    pub fn post(url: impl Into<String>) -> Self {
        Self {
            method: Method::POST,
            ..Self::get(url)
        }
    }

    /// Adds a JSON body.
    #[must_use]
    pub fn json(mut self, body: Value) -> Self {
        self.json = Some(body);
        self
    }

    /// Adds a form.
    #[must_use]
    pub fn form(mut self, fields: Vec<(String, String)>) -> Self {
        self.form = fields;
        self
    }

    /// Adds a call to an older service.
    #[must_use]
    pub fn soap(mut self, call: Soap) -> Self {
        self.soap = Some(call);
        self
    }

    /// Adds a header.
    #[must_use]
    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    /// Adds a user name and password.
    #[must_use]
    pub fn basic_auth(mut self, username: &str, password: &str) -> Self {
        self.basic = Some((username.to_owned(), password.to_owned()));
        self
    }

    /// Adds a bearer token.
    #[must_use]
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }
}

/// A gateway's answer.
#[derive(Clone, Debug)]
pub struct Response {
    /// The HTTP status.
    pub status: u16,
    /// The headers.
    pub headers: HeaderMap,
    /// The text, for the gateways that answer with something other than JSON.
    pub raw: String,
    /// The JSON.
    pub body: Body,
}

impl Deref for Response {
    type Target = Body;

    fn deref(&self) -> &Body {
        &self.body
    }
}

impl Response {
    /// A header, or nothing when the answer doesn't have it.
    pub fn header(&self, name: &str) -> &str {
        self.headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }

    /// Whether the HTTP status is a 2xx, and the answer is not a web page: a gateway that is closed
    /// for repairs can send one with the status 200.
    pub fn ok(&self) -> bool {
        let page = |start: &str| {
            let raw = self.raw.trim_start().as_bytes();
            raw.get(..start.len())
                .is_some_and(|raw| raw.eq_ignore_ascii_case(start.as_bytes()))
        };

        self.status >= 200 && self.status < 300 && !page("<!doctype html") && !page("<html")
    }

    /// The error for an answer that has a code of the gateway, or none that `known` has.
    pub fn failure(&self, known: Option<Code>, bank_code: impl Into<String>, bank_message: impl Into<String>) -> Error {
        let code = known.unwrap_or(match self.status {
            401 => Code::InvalidCredentials,
            429 => Code::TooManyRequests,
            500.. => Code::GatewayError,
            _ => Code::UnknownError,
        });
        let mut bank_code = bank_code.into();
        if bank_code.is_empty() {
            let _ = write!(bank_code, "HTTP {}", self.status);
        }

        Error::new(code, bank_code, bank_message)
    }
}

impl Client {
    /// Sends a request once. No answer is [`Code::GatewayUnreachable`]; any answer, whatever its
    /// status is, is a [`Response`].
    ///
    /// # Errors
    ///
    /// Returns an error when no answer came, or when the request can't be sent.
    pub async fn send(&self, request: Request) -> Result<Response> {
        let started = Instant::now();
        let mut pending = CLIENT
            .request(request.method.clone(), &request.url)
            .accept_json()
            .timeout(self.timeout);
        for (name, value) in &request.headers {
            pending = pending.header(name, value);
        }
        if let Some((username, password)) = &request.basic {
            pending = pending.basic_auth(username, password);
        }
        if let Some(token) = &request.token {
            pending = pending.token(token);
        }
        let mut sent = String::new();
        if let Some(json) = request.json {
            pending = pending.json(&json);
            if self.log_bodies {
                sent = mask::json(json).to_string();
            }
        } else if !request.form.is_empty() {
            if self.log_bodies {
                sent = mask::form(request.form.iter().map(|(name, value)| (&**name, &**value)));
            }
            pending = pending.form(request.form);
        } else if let Some(soap) = &request.soap {
            if self.log_bodies {
                sent = mask::form(soap.fields.iter().map(|(name, value)| (*name, &**value)));
            }
            pending = pending
                .header("SOAPAction", soap.action())
                .body(soap.xml(), "text/xml; charset=UTF-8");
        }

        let method = request.method.as_str();
        let url = mask::url(&request.url);
        let answer = pending.await;
        let duration_ms = millis(started);
        match answer {
            Ok(answer) => {
                let status = answer.status().as_u16();
                let headers = answer.headers().clone();
                let raw = answer.text().into_owned();
                let body = if request.soap.is_some() {
                    Soap::leaves(&raw)
                } else {
                    Body::parse(answer.bytes())
                };
                if self.log_bodies {
                    let received = match &body.0 {
                        Value::Null => mask::text(&raw),
                        json => mask::json(json.clone()).to_string(),
                    };
                    tracing::info!(
                        method,
                        url,
                        duration_ms,
                        http_status = status,
                        sent,
                        received,
                        "pardakht: request"
                    );
                } else {
                    tracing::info!(method, url, duration_ms, http_status = status, "pardakht: request");
                }

                Ok(Response {
                    status,
                    headers,
                    raw,
                    body,
                })
            }
            Err(client::Error::Connection(error)) => {
                let error = mask::text(&error.to_string());
                tracing::warn!(method, url, duration_ms, sent, error, "pardakht: no answer");

                Err(Error::caused(Code::GatewayUnreachable, error))
            }
            Err(error) => Err(Error::caused(Code::UnknownError, mask::text(&error.to_string()))),
        }
    }
}

impl Client {
    /// Keeps the receipt that the callback brought for this payment only. It is for a gateway whose
    /// bank knows a payment by its receipt and not by its token: without it, a customer could bring
    /// the receipt of one order to another order of the same amount. Such banks take a new receipt
    /// back within the hour.
    ///
    /// # Errors
    ///
    /// Returns [`Code::CallbackMismatch`] when the receipt is of another payment.
    pub async fn claim(&self, payment: &Payment, receipt: &str) -> Result<()> {
        let key = key(&["receipt", &payment.gateway, receipt]);
        let day = ExactDuration::from(Duration::from_secs(86_400));
        if quietly("receipt not kept", cache::add(&key, &payment.token, day).await) != Some(false) {
            return Ok(());
        }
        let owner: Option<String> = quietly("receipt not kept", cache::get(&key).await).flatten();
        if owner.is_some_and(|owner| owner != payment.token) {
            return Err(Error::new(
                Code::CallbackMismatch,
                "",
                "the receipt is of another payment",
            ));
        }

        Ok(())
    }
}

/// Keeps a gateway's access token in the cache, for the gateways that give one for some time.
pub struct Access<'a, F> {
    /// Tells the tokens of two accounts apart.
    pub account: &'a [&'a str],
    /// Gets a new token and the seconds it lives.
    pub login: F,
}

impl<F, Fut> Access<'_, F>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<(String, i64)>>,
{
    /// Adds the access token to a request. A gateway that answers 401 did nothing, so the request
    /// goes once more with a new token.
    ///
    /// # Errors
    ///
    /// Returns the errors of the login and of [`Client::send`].
    pub async fn send(&self, client: &Client, request: Request) -> Result<Response> {
        let mut parts = vec!["token"];
        parts.extend(self.account);
        let key = key(&parts);
        let cached: Option<String> = quietly("no cache", cache::get(&key).await).flatten();
        if let Some(token) = &cached {
            let response = client.send(request.clone().token(token)).await?;
            if response.status != 401 {
                return Ok(response);
            }
        }
        let token = self.token(client, &key, cached).await?;

        client.send(request.token(token)).await
    }

    /// Gets a new token, and one is enough for all requests that need it at the same time. `ended`
    /// is the token that doesn't work any more.
    async fn token(&self, client: &Client, key: &str, ended: Option<String>) -> Result<String> {
        let timeout = client.timeout;
        let lock = quietly(
            "no lock",
            cache::lock(&format!("{key}:login"), ExactDuration::from(*timeout * 2)),
        );
        let mut held = None;
        if let Some(lock) = &lock {
            held = quietly("no lock", lock.block(timeout).await).map(|()| lock);
        }
        let mut token = None;
        if held.is_some() {
            token = quietly("no cache", cache::get::<String>(key).await).flatten();
        }
        let result = match token.filter(|token| Some(token) != ended.as_ref()) {
            Some(token) => Ok(token),
            None => self.fetch(key).await,
        };
        if let Some(lock) = held {
            quietly("not unlocked", lock.release().await);
        }

        result
    }

    async fn fetch(&self, key: &str) -> Result<String> {
        let (token, life) = (self.login)().await?;
        let life = Duration::from_secs(u64::try_from(life - 60).unwrap_or(1).max(1));
        quietly("not cached", cache::put(key, &token, ExactDuration::from(life)).await);

        Ok(token)
    }
}

/// The newest value of a secret that its service replaces at each use, such as a refresh token.
/// `first` is the application's setting, and a new setting starts over.
pub async fn newest(first: &str) -> String {
    quietly("no cache", cache::get(&key(&["rotating", first])).await)
        .flatten()
        .unwrap_or_else(|| first.to_owned())
}

/// Keeps the next value for [`newest`].
pub async fn keep(first: &str, next: &str, life: Duration) {
    quietly(
        "a new refresh token is lost, and the application needs one from the gateway's panel",
        cache::put(&key(&["rotating", first]), next, ExactDuration::from(life)).await,
    );
}

/// The value, or a line in the log: a payment must not fail for the cache.
pub fn quietly<T>(message: &str, result: laravel::Result<T>) -> Option<T> {
    result
        .inspect_err(|error| tracing::error!(%error, "pardakht: {message}"))
        .ok()
}

/// Hides the parts, because a gateway's token can be a secret.
pub fn key(parts: &[&str]) -> String {
    let hash = Sha256::digest(parts.join("\n"));

    format!("pardakht:{}", &hex(&hash)[..40])
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

pub fn millis(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}
