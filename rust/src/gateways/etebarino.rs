use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{encode, fields, number, or, same};
use crate::provider::setting;
use crate::{Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Request, Response, Result, Status};

/// Etebarino, which is paid in installments.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Etebarino {
    /// The gateway's name, which its variables start with. Empty is `etebarino`.
    pub name: String,
    /// `ETEBARINO_MERCHANT_CODE`.
    pub merchant_code: String,
    /// `ETEBARINO_TERMINAL_CODE`.
    pub terminal_code: String,
    /// `ETEBARINO_USERNAME`.
    pub username: String,
    /// `ETEBARINO_PASSWORD`.
    pub password: String,
}

#[async_trait]
impl Gateway for Etebarino {
    fn info(&self) -> Info {
        Info::new(&self.name, "etebarino", "اعتبارینو", Kind::PayLater)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant_code, env, &name, "MERCHANT_CODE");
        setting(&mut self.terminal_code, env, &name, "TERMINAL_CODE");
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");

        Ok(())
    }

    /// An item's category is the product group that Etebarino gave the shop.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "merchantRefCode": number(&order.id),
            "description": order.description,
            "returnUrl": order.callback_url,
            "paymentItems": lines(order),
        });
        let res = self
            .send(client, "request-payment", fields(body, &[], &order.extra))
            .await?;
        // The answer is the token itself, with or without quotes.
        payment.token = or(res.text([]), || res.text(["token"]));
        if payment.token.is_empty() && !res.raw.starts_with(['{', '[']) {
            payment.token = res.raw.trim().to_owned();
        }
        if payment.token.is_empty() {
            return Err(res.failure(None, "", res.text(["message"])));
        }
        payment.redirect_url = format!(
            "https://panel.etebarino.com/gateway/public/ipg?token={}",
            encode(&payment.token)
        );

        Ok(())
    }

    /// Asks for the money, with the receipt that only the callback has.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            let result = callback.get("result");
            match result.to_lowercase().as_str() {
                "" | "ok" => {}
                "canceled_by_user" => return Err(Error::new(Code::Canceled, result, "")),
                _ => return Err(Error::new(Code::NotPaid, result, "")),
            }
            if !callback.get("merchantRefCode").is_empty() {
                let id = number(&payment.id).to_string();
                same(callback.get("merchantRefCode"), &id, "merchantRefCode")?;
            }
            let receipt = callback.get("referenceCode");
            if receipt.is_empty() {
                return Err(Error::new(Code::NotPaid, "", "the callback has no referenceCode"));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let body = json!({ "merchantRefCode": number(&payment.id), "referenceCode": payment.reference });
        self.send(client, "verify-payment", body).await?;
        payment.status = Status::Paid;
        payment.tracking_code.clone_from(&payment.reference);

        Ok(())
    }
}

/// What the customer pays for. Etebarino takes their total, so they are one line when the items
/// alone are not the amount.
fn lines(order: &Order) -> Vec<Value> {
    if order.items.is_empty() || order.items_total() != order.amount {
        let group = order.items.first().map_or("", |item| &item.category);

        return vec![json!({ "productGroup": group, "amount": order.amount, "description": order.description })];
    }

    order
        .items
        .iter()
        .map(|item| {
            let amount = item.price.rials() * item.count;

            json!({ "productGroup": item.category, "amount": amount, "description": item.name })
        })
        .collect()
}

impl Etebarino {
    async fn send(&self, client: &Client, path: &str, mut body: Value) -> Result<Response> {
        body["merchantCode"] = json!(self.merchant_code);
        body["terminalCode"] = json!(self.terminal_code);
        body["terminalUser"] = json!(self.username);
        body["terminalPass"] = json!(self.password);
        let url = format!("https://api.etebarino.com/public/merchant/{path}");
        let res = client.send(Request::post(url).json(body)).await?;
        if !res.ok() {
            return Err(res.failure(None, "", res.text(["message"])));
        }

        Ok(res)
    }
}
