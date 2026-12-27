use async_trait::async_trait;
use laravel::config::Env;
use serde_json::json;

use super::{fields, form, same};
use crate::provider::{setting, variable};
use crate::{
    Body, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Refund, Request, Response, Result,
    Status,
};

/// [Shepa](https://shepa.com/doc/rial-gateway/).
#[derive(Clone, Default)]
pub struct Shepa {
    /// The gateway's name, which its variables start with. Empty is `shepa`.
    pub name: String,
    /// `SHEPA_API_KEY`.
    pub api_key: String,
    /// `SHEPA_SANDBOX`, which pays with no money.
    pub sandbox: bool,
}

#[async_trait]
impl Gateway for Shepa {
    fn info(&self) -> Info {
        Info::new(&self.name, "shepa", "شپا", Kind::Facilitator)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");
        self.sandbox = self.sandbox || env.get(&variable(&name, "SANDBOX")).unwrap_or(false);

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let body = json!({ "api": self.api_key, "amount": order.amount, "callback": order.callback_url });
        let optional = [
            ("mobile", &*customer.mobile),
            ("email", &*customer.email),
            ("description", &*order.description),
        ];
        let request = Request::post(format!("{}/api/v1/token", self.host()));
        let body = form(fields(body, &optional, &order.extra));
        payment.token = result(&client.send(request.form(body)).await?)?.text(["token"]);
        payment.redirect_url = format!("{}/v1/{}", self.host(), payment.token);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("token"), &payment.token, "token")?;
            if callback.get("status") != "success" {
                return Err(Error::new(Code::NotPaid, callback.get("status"), ""));
            }
        }
        let body = json!({ "api": self.api_key, "token": payment.token, "amount": payment.amount });
        let request = Request::post(format!("{}/api/v1/verify", self.host())).json(body);
        let res = result(&client.send(request).await?)?;
        payment.took(Money::rial(res.int(["amount"])))?;
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["refid"]);
        payment.reference = res.text(["transaction_id"]);
        payment.card = res.text(["card_pan"]);

        Ok(())
    }

    /// From the balance of the refund service, which Shepa turns on.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        if payment.reference.is_empty() {
            let message = "the payment has no reference, so it was not verified";
            return Err(Error::new(Code::InvalidState, "", message));
        }
        let body = json!({ "api": self.api_key, "amount": refund.amount, "transaction_id": payment.reference });
        let request = Request::post(format!("{}/api/v1/refund-transaction", self.host())).json(body);
        let res = client.send(request).await?;
        if !res.is_true(["success"]) {
            return Err(failed(&res));
        }
        refund.status = Status::RefundPending;
        refund.tracking_code = res.text(["result"]);

        Ok(())
    }

    /// Shepa has no call for it.
    async fn refund_status(&self, _: &Client, _: &Payment, _: &mut Refund) -> Result<()> {
        Err(Error::new(
            Code::Unsupported,
            "",
            "look for the refund in Shepa's panel",
        ))
    }
}

/// Returns what is under `result`.
fn result(res: &Response) -> Result<Body> {
    let result = res.at(["result"]);
    if !result.text(["token"]).is_empty() || !result.text(["refid"]).is_empty() {
        return Ok(result);
    }

    Err(failed(res))
}

/// Shepa's errors have no codes.
fn failed(res: &Response) -> Error {
    let mut messages = vec![res.text(["error"]), res.text(["message"])];
    messages.extend(
        [res.list(["error"]), res.list(["errors"])]
            .concat()
            .iter()
            .map(|text| text.text([])),
    );
    let message = messages.into_iter().find(|message| !message.is_empty());

    res.failure(None, "", message.unwrap_or_default())
}

impl Shepa {
    fn host(&self) -> &'static str {
        if self.sandbox {
            "https://sandbox.shepa.com"
        } else {
            "https://merchant.shepa.com"
        }
    }
}
