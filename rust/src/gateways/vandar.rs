use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, or, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [Vandar](https://docs.vandar.io/ipg_service).
#[derive(Clone, Default)]
pub struct Vandar {
    /// The gateway's name, which its variables start with. Empty is `vandar`.
    pub name: String,
    /// `VANDAR_API_KEY`.
    pub api_key: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "IPG_TRANSACTION_AMOUNT_LIMIT_EXCEEDED" => Code::AmountOutOfRange,
        "IPG_DAILY_TRANSACTION_COUNT_LIMIT_EXCEEDED" | "IPG_DAILY_TRANSACTION_AMOUNT_LIMIT_EXCEEDED" => {
            Code::NotAllowed
        }
        "0" => Code::PaymentNotFound,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Vandar {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(1_000)),
            ..Info::new(&self.name, "vandar", "وندار", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({ "amount": order.amount, "callback_url": order.callback_url, "factorNumber": order.id });
        let optional = [
            ("mobile_number", &*order.customer.mobile),
            ("description", &order.description),
        ];
        let res = self.send(client, "send", fields(body, &optional, &order.extra)).await?;
        if res.text(["status"]) != "1" {
            return Err(failure(&res));
        }
        payment.token = res.text(["token"]);
        payment.redirect_url = format!("https://ipg.vandar.io/v4/{}", payment.token);

        Ok(())
    }

    /// Works for 20 minutes. Vandar answers a verify only once, so the transaction comes first and
    /// tells whether an earlier one was lost.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("token"), &payment.token, "token")?;
            if callback.get("payment_status") != "OK" {
                return Err(Error::new(Code::NotPaid, callback.get("payment_status"), ""));
            }
        }
        let res = self
            .send(client, "transaction", json!({ "token": payment.token }))
            .await?;
        let state = res.text(["code"]);
        match state.as_str() {
            "1" | "2" => {}
            "3" => return Err(Error::new(Code::VerifyExpired, state, res.text(["message"]))),
            "4" => return Err(Error::new(Code::NotPaid, state, res.text(["message"]))),
            _ => return Err(failure(&res)),
        }
        // The amount has the fee too when the customer pays it.
        if res.int(["amount"]) < payment.amount.rials() {
            let message = format!("the payment is of {}", res.text(["amount"]));
            return Err(Error::new(Code::AmountMismatch, "", message));
        }
        payment.tracking_code = res.text(["transId"]);
        payment.reference = or(res.text(["trackingCode"]), || res.text(["refnumber"]));
        payment.card = res.text(["cardNumber"]);
        payment.already_verified = state == "2";

        if !payment.already_verified {
            let res = self.send(client, "verify", json!({ "token": payment.token })).await?;
            if res.text(["status"]) != "1" {
                return Err(failure(&res));
            }
        }
        payment.status = Status::Paid;

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let res = self
            .send(client, "transaction", json!({ "token": payment.token }))
            .await?;
        payment.status = match res.text(["code"]).as_str() {
            "1" => Status::Pending,
            "2" => Status::Paid,
            "3" | "4" => Status::Failed,
            _ => return Err(failure(&res)),
        };

        Ok(())
    }
}

fn failure(res: &Response) -> Error {
    let message = or(res.text(["message"]), || {
        res.list(["errors"])
            .first()
            .map(|error| error.text([]))
            .unwrap_or_default()
    });
    let bank_code = res.text(["code"]);

    res.failure(code(&bank_code), bank_code, message)
}

impl Vandar {
    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["api_key"] = json!(self.api_key);

        client
            .send(Request::post(format!("https://ipg.vandar.io/api/v4/{method}")).json(body))
            .await
    }
}
