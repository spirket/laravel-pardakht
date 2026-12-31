use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, same_amount};
use crate::provider::{setting, variable};
use crate::{
    Access, Body, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result,
    Status,
};

/// Bajet, which is paid in installments.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Bajet {
    /// The gateway's name, which its variables start with. Empty is `bajet`.
    pub name: String,
    /// `BAJET_USERNAME`.
    pub username: String,
    /// `BAJET_PASSWORD`.
    pub password: String,
    /// `BAJET_TERMINAL_ID`.
    pub terminal_id: String,
    /// `BAJET_URL`, for another server.
    pub url: String,
}

#[async_trait]
impl Gateway for Bajet {
    fn info(&self) -> Info {
        Info::new(&self.name, "bajet", "باجت", Kind::PayLater)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");
        setting(&mut self.terminal_id, env, &name, "TERMINAL_ID");
        if self.url.is_empty() {
            self.url = env
                .get(&variable(&name, "URL"))
                .unwrap_or_else(|| "https://jetpay.mybajet.ir".to_owned());
        }

        Ok(())
    }

    /// The order's extra can have the customer's `nationalId`, and the `basketItems` with the brand
    /// and product type that Bajet has numbers for.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({ "orderId": order.id, "amount": order.amount, "returnUrl": order.callback_url });
        let body = fields(body, &[("mobile", order.mobile())], &order.extra);
        let res = self.send(client, "order", body).await?;
        payment.token = res.text(["referenceId"]);
        payment.redirect_url = res.text(["referUrl"]);

        Ok(())
    }

    /// Asks for the money after Bajet tells that the customer paid it.
    async fn verify(&self, client: &Client, payment: &mut Payment, _: Option<&Callback>) -> Result<()> {
        let res = self.inquire(client, payment).await?;
        let status = res.text(["finalStatus"]);
        same_amount(res.int(["amount"]), payment, status == "VERIFIED")?;
        match status.as_str() {
            "VERIFIED" => payment.already_verified = true,
            "SUCCESS" => {
                let res = self.send(client, "verify", reference(payment)).await?;
                payment.took(Money::rial(res.int(["creditAmount"]) + res.int(["cashAmount"])))?;
            }
            "INIT" | "PEND" => return Err(Error::new(Code::InProgress, status, "")),
            "FAILED" | "REVERSE" | "REFUND" => return Err(Error::new(Code::NotPaid, status, "")),
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        }
        payment.status = Status::Paid;
        payment.tracking_code.clone_from(&payment.token);

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let status = self.inquire(client, payment).await?.text(["finalStatus"]);
        payment.status = match status.as_str() {
            "INIT" | "PEND" | "SUCCESS" => Status::Pending,
            "VERIFIED" => Status::Paid,
            "REVERSE" => Status::Reversed,
            "REFUND" => Status::Refunded,
            "FAILED" => Status::Failed,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }
}

fn reference(payment: &Payment) -> Value {
    json!({ "referenceId": payment.token })
}

/// Returns what is under `result`.
fn result(res: &Response) -> Result<Body> {
    if !res.ok() || !res.is_true(["success"]) {
        let error = res.at(["result", "error"]);
        return Err(res.failure(None, error.text(["code"]), error.text(["message"])));
    }

    Ok(res.at(["result"]))
}

impl Bajet {
    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<Body> {
        self.send(client, "inquiry", reference(payment)).await
    }

    async fn send(&self, client: &Client, path: &str, body: Value) -> Result<Body> {
        let access = Access {
            account: &[&self.url, &self.terminal_id, &self.username],
            login: || self.login(client),
        };
        let request = Request::post(format!("{}/api/v1/jetpay/{path}", self.url)).json(body);

        result(&access.send(client, request).await?)
    }

    /// Bajet doesn't tell how long a token lives, and a 401 brings a new one.
    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let body = json!({ "username": self.username, "password": self.password, "terminalId": self.terminal_id });
        let request = Request::post(format!("{}/api/v1/jetpay/token", self.url)).json(body);
        let res = result(&client.send(request).await?)?;

        Ok((res.text(["token"]), 1200))
    }
}
