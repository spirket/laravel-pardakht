use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, or};
use crate::provider::setting;
use crate::{Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Request, Response, Result, Status};

/// Vibe, which is paid in installments.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Vibe {
    /// The gateway's name, which its variables start with. Empty is `vibe`.
    pub name: String,
    /// `VIBE_API_KEY`.
    pub api_key: String,
}

#[async_trait]
impl Gateway for Vibe {
    fn info(&self) -> Info {
        Info::new(&self.name, "vibe", "وایب", Kind::PayLater)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");

        Ok(())
    }

    /// The items are required.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let items: Vec<_> = order
            .items
            .iter()
            .map(|item| {
                json!({
                    "id": item.id,
                    "name": item.name,
                    "price": item.price,
                    "quantity": item.count,
                    "discount": 0,
                    "category": item.category,
                })
            })
            .collect();
        let body = json!({
            "order_id": order.id,
            "cart_amount": order.amount,
            "callback_url": order.callback_url,
            "data": {
                "goods_amount": order.amount.rials() - order.tax.rials(),
                "tax": order.tax,
                "items": items,
            },
        });
        let res = self.send(client, "", fields(body, &[], &order.extra)).await?;
        payment.redirect_url = res.text(["payment_url"]);
        if payment.redirect_url.is_empty() {
            return Err(failed(&res));
        }
        payment.token.clone_from(&order.id);

        Ok(())
    }

    /// Vibe's answer has no amount: it is the one that the order was registered with.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback
            && callback.get("result") != "OK"
        {
            return Err(Error::new(Code::NotPaid, callback.get("result"), ""));
        }
        let receipt = callback.map_or("", |callback| callback.get("ref_id")).to_owned();
        let body = json!({ "order_id": payment.id, "ref_id": or(receipt, || payment.id.clone()) });
        let res = self.send(client, "verify", body).await?;
        if !res.is_true(["status"]) && !["1", "OK"].contains(&res.text(["status"]).as_str()) {
            return Err(failed(&res));
        }
        if res.text(["order_id"]) != payment.id {
            return Err(Error::new(
                Code::CallbackMismatch,
                "",
                "the answer has another order_id",
            ));
        }
        payment.status = Status::Paid;
        payment.tracking_code = or(res.text(["ref_id"]), || payment.id.clone());

        Ok(())
    }
}

fn failed(res: &Response) -> Error {
    res.failure(None, res.text(["code"]), res.text(["message"]))
}

impl Vibe {
    async fn send(&self, client: &Client, path: &str, body: Value) -> Result<Response> {
        let url = format!("https://credit.vibe.ir/merchants/api/v1/orders/{path}");

        client
            .send(Request::post(url).json(body).header("X-API-Key", &self.api_key))
            .await
    }
}
