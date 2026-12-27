use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{encode, fields, or, same};
use crate::provider::setting;
use crate::{Callback, Client, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status};

/// [Payfa](https://payfa.com).
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Payfa {
    /// The gateway's name, which its variables start with. Empty is `payfa`.
    pub name: String,
    /// `PAYFA_API_KEY`.
    pub api_key: String,
}

#[async_trait]
impl Gateway for Payfa {
    fn info(&self) -> Info {
        Info::new(&self.name, "payfa", "پی‌فا", Kind::Facilitator)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({ "amount": order.amount, "callbackUrl": order.callback_url, "invoiceId": order.id });
        let body = fields(body, &[("mobileNumber", &order.customer.mobile)], &order.extra);
        payment.token = self.send(client, "Request", body).await?.text(["paymentId"]);
        payment.redirect_url = format!("https://payment.payfa.ir/v2/api/Transaction/Pay/{}", payment.token);

        Ok(())
    }

    /// The amount is the one that the payment was registered with, and Payfa doesn't always repeat
    /// it.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("paymentId"), &payment.token, "paymentId")?;
        }
        let path = format!("Verify/{}", encode(&payment.token));
        let res = self.send(client, &path, json!({})).await?;
        if !res.text(["amount"]).is_empty() {
            payment.took(Money::rial(res.int(["amount"])))?;
        }
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["transactionId"]);
        payment.card = res.text(["cardNumber"]);

        Ok(())
    }
}

impl Payfa {
    /// Payfa's errors have no code but the HTTP status.
    async fn send(&self, client: &Client, path: &str, body: Value) -> Result<Response> {
        let url = format!("https://payment.payfa.com/v2/api/Transaction/{path}");
        let res = client
            .send(Request::post(url).json(body).header("X-API-Key", &self.api_key))
            .await?;
        if res.status != 200 || (res.text(["paymentId"]).is_empty() && res.text(["transactionId"]).is_empty()) {
            let message = or(res.text(["title"]), || res.text(["message"]));
            return Err(res.failure(None, res.status.to_string(), message));
        }

        Ok(res)
    }
}
