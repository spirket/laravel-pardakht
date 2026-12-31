use async_trait::async_trait;
use laravel::config::Env;
use std::time::UNIX_EPOCH;

use serde_json::{Map, Value, json};

use super::{encode, fields, or, same};
use crate::provider::{setting, variable};
use crate::{
    Access, Callback, Client, Code, Delivery, Error, Gateway, Info, Kind, Money, Order, Payment, Refund, Request,
    Response, Result, Status,
};

/// [Digipay](https://www.mydigipay.com/developers/docs/upg/): from the wallet and cards, and with credit
/// and buy now, pay later.
#[derive(Clone, Default)]
pub struct Digipay {
    /// The gateway's name, which its variables start with. Empty is `digipay`.
    pub name: String,
    /// `DIGIPAY_CLIENT_ID`.
    pub client_id: String,
    /// `DIGIPAY_CLIENT_SECRET`.
    pub client_secret: String,
    /// `DIGIPAY_USERNAME`.
    pub username: String,
    /// `DIGIPAY_PASSWORD`.
    pub password: String,
    /// `DIGIPAY_URL`, for a test server.
    pub url: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1054" | "9001" | "9030" => Code::InvalidRequest,
        "1103" => Code::NotAllowed,
        "1121" | "9000" => Code::PaymentNotFound,
        "6024" | "9008" => Code::DuplicateOrder,
        "6312" | "9035" => Code::RefundNotAllowed,
        "6313" => Code::RefundFailed,
        "9003" | "9009" => Code::VerifyExpired,
        "9004" => Code::InProgress,
        "9005" | "9012" => Code::InvalidState,
        "9006" | "9010" => Code::GatewayError,
        "9007" => Code::NotPaid,
        "9011" => Code::UnknownResult,
        "9022" => Code::RefundExceedsPayment,
        "9031" | "9036" => Code::CustomerNotEligible,
        "10205" => Code::AmountOutOfRange,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Digipay {
    fn info(&self) -> Info {
        Info::new(&self.name, "digipay", "دیجی‌پی", Kind::PayLater)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.client_id, env, &name, "CLIENT_ID");
        setting(&mut self.client_secret, env, &name, "CLIENT_SECRET");
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");
        if self.url.is_empty() {
            self.url = env
                .get(&variable(&name, "URL"))
                .unwrap_or_else(|| "https://api.mydigipay.com/digipay/api".to_owned());
        }

        Ok(())
    }

    /// The customer's mobile number is required.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let mut body = json!({
            "amount": order.amount,
            "cellNumber": order.mobile(),
            "providerId": order.id,
            "callbackUrl": order.callback_url,
        });
        if !order.items.is_empty() {
            let items: Vec<_> = order
                .items
                .iter()
                .map(|item| {
                    json!({
                        "productCode": item.id,
                        "brand": item.brand,
                        "productType": item.kind as i64 + 1,
                        "count": item.count,
                    })
                })
                .collect();
            let basket: String = order.id.chars().take(30).collect();
            body["basketDetailsDto"] = json!({ "basketId": basket, "items": items });
        }
        let request = self.post("tickets/business", WALLET, fields(body, &[], &order.extra));
        let res = self.send(client, request).await?;
        payment.token = res.text(["ticket"]);
        payment.redirect_url = res.text(["redirectUrl"]);

        Ok(())
    }

    /// Works for 3 minutes. Digipay gives the same answer each time.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            let (provider, result) = (callback.get("providerId"), callback.get("result"));
            let tracking = callback.get("trackingCode");
            if provider.is_empty() {
                return Err(Error::new(Code::Canceled, "", ""));
            }
            same(provider, &payment.id, "providerId")?;
            if result == "FAILURE" || tracking.is_empty() {
                return Err(Error::new(Code::NotPaid, result, ""));
            }
            if callback.get("amount") != payment.amount.rials().to_string() {
                return Err(Error::new(Code::AmountMismatch, "", "the callback has another amount"));
            }
            tracking.clone_into(&mut payment.tracking_code);
            let kind = or(callback.get("type").to_owned(), || WALLET.to_owned());
            payment.meta = [("type".to_owned(), kind)].into();
        } else if payment.tracking_code.is_empty() {
            // Only the callback has the tracking code. Digipay gives the money back by itself when
            // nobody verifies.
            return Err(Error::new(Code::InProgress, "", "the customer has not come back"));
        }

        let body = json!({ "trackingCode": payment.tracking_code, "providerId": payment.id });
        let res = self
            .send(client, self.post("purchases/verify", payment.meta("type"), body))
            .await?;
        payment.took(Money::rial(res.int(["amount"])))?;
        payment.status = Status::Paid;
        payment.reference = res.text(["rrn"]);
        payment.card = res.text(["maskedPan"]);

        Ok(())
    }

    /// Digipay registers it and does it later.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let body = json!({
            "providerId": refund.id,
            "amount": refund.amount,
            "saleTrackingCode": payment.tracking_code,
        });
        let body = fields(body, &[("description", &refund.reason)], &Map::new());
        let res = self
            .send(client, self.post("refunds", payment.meta("type"), body))
            .await?;
        refund.status = Status::RefundPending;
        refund.tracking_code = res.text(["trackingCode"]);

        Ok(())
    }

    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let url = self.url(&format!("refunds/{}", encode(&refund.id)), payment.meta("type"));
        let res = self
            .send(client, headers(Request::get(url)))
            .await
            .map_err(|mut error| {
                if error.bank_code == "1121" {
                    error.code = Code::RefundNotFound;
                }

                error
            })?;
        refund.tracking_code = or(res.text(["trackingCode"]), || refund.tracking_code.clone());
        let status = res.text(["status"]);
        refund.status = match status.as_str() {
            "0" => Status::Refunded,
            "1" => Status::Failed,
            "2" => Status::RefundPending,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }

    /// Credit and buy now, pay later purchases need it.
    async fn deliver(&self, client: &Client, payment: &Payment, delivery: &Delivery) -> Result<()> {
        let at = delivery.at.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        let body = json!({
            "deliveryDate": u64::try_from(at).unwrap_or_default(),
            "invoiceNumber": delivery.invoice,
            "trackingCode": payment.tracking_code,
            "products": delivery.products,
        });

        self.send(client, self.post("purchases/deliver", payment.meta("type"), body))
            .await
            .map(drop)
    }
}

/// The type of a purchase whose callback doesn't tell one.
const WALLET: &str = "11";

fn headers(request: Request) -> Request {
    request.header("Agent", "WEB").header("Digipay-Version", "2022-02-02")
}

impl Digipay {
    fn url(&self, path: &str, kind: &str) -> String {
        let kind = if kind.is_empty() { WALLET } else { kind };

        format!("{}/{path}?type={}", self.url, encode(kind))
    }

    fn post(&self, path: &str, kind: &str, body: Value) -> Request {
        headers(Request::post(self.url(path, kind)).json(body))
    }

    async fn send(&self, client: &Client, request: Request) -> Result<Response> {
        let access = Access {
            account: &[&self.url, &self.client_id, &self.username],
            login: || self.login(client),
        };
        let res = access.send(client, request).await?;
        let bank_code = res.text(["result", "status"]);
        if res.ok() && bank_code == "0" {
            return Ok(res);
        }

        Err(res.failure(code(&bank_code), bank_code, res.text(["result", "message"])))
    }

    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let form = [
            ("username", &*self.username),
            ("password", &self.password),
            ("grant_type", "password"),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned()));
        let request = Request::post(format!("{}/oauth/token", self.url))
            .basic_auth(&self.client_id, &self.client_secret)
            .form(form.into());
        let res = client.send(request).await?;
        let token = res.text(["access_token"]);
        if res.ok() && !token.is_empty() {
            return Ok((token, res.int(["expires_in"])));
        }
        let bank_code = res.text(["result", "status"]);

        Err(res.failure(code(&bank_code), bank_code, res.text(["result", "message"])))
    }
}
