use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, or, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [Zibal](https://help.zibal.ir/ipg). The merchant `zibal` pays with no money.
#[derive(Clone, Default)]
pub struct Zibal {
    /// The gateway's name, which its variables start with. Empty is `zibal`.
    pub name: String,
    /// `ZIBAL_MERCHANT`.
    pub merchant: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "102" | "104" => Code::InvalidMerchant,
        "103" => Code::MerchantInactive,
        "105" | "113" => Code::AmountOutOfRange,
        "106" => Code::InvalidCallbackUrl,
        "107" | "108" | "109" | "110" | "111" | "114" | "116" | "117" | "118" | "140" | "141" => Code::InvalidRequest,
        "112" => Code::NotAllowed,
        "115" => Code::InvalidIp,
        "202" => Code::NotPaid,
        "203" => Code::PaymentNotFound,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Zibal {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(1_000)),
            max: Some(Money::rial(4_000_000_000)),
            ..Info::new(&self.name, "zibal", "زیبال", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant, env, &name, "MERCHANT");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({ "amount": order.amount, "callbackUrl": order.callback_url, "orderId": order.id });
        let optional = [("description", &*order.description), ("mobile", &order.customer.mobile)];
        let res = self
            .send(client, "request", fields(body, &optional, &order.extra))
            .await?;
        payment.token = res.text(["trackId"]);
        payment.redirect_url = format!("https://gateway.zibal.ir/start/{}", payment.token);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("trackId"), &payment.token, "trackId")?;
            if callback.get("success") != "1" {
                let status = callback.get("status");
                let reason = wrong(status).unwrap_or(Code::NotPaid);
                return Err(Error::new(reason, status, ""));
            }
        } else {
            // Verify calls a payment not paid whose customer is still at the bank, so without a
            // callback the status comes first.
            let status = self.inquire(client, payment).await?.text(["status"]);
            if let Some(reason) = wrong(&status) {
                return Err(Error::new(reason, status, ""));
            }
        }

        let mut res = self.send(client, "verify", track_id(payment)).await?;
        payment.already_verified = res.text(["result"]) == "201";
        if payment.already_verified {
            // The answer to a second verify has no details.
            res = self.inquire(client, payment).await?;
            let status = res.text(["status"]);
            if status != "1" {
                return Err(Error::new(Code::InvalidState, status, ""));
            }
        }
        payment.took(Money::rial(res.int(["amount"])))?;
        payment.status = Status::Paid;
        payment.tracking_code = or(res.text(["refNumber"]), || payment.token.clone());
        payment.card = res.text(["cardNumber"]);

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let status = self.inquire(client, payment).await?.text(["status"]);
        payment.status = match (status.as_str(), wrong(&status)) {
            ("1", _) => Status::Paid,
            ("2" | "-1", _) => Status::Pending,
            ("15", _) => Status::Refunded,
            ("16", _) => Status::RefundPending,
            ("18", _) => Status::Reversed,
            (_, Some(Code::Canceled)) => Status::Canceled,
            (_, Some(Code::NotPaid)) => Status::Failed,
            (_, reason) => return Err(Error::new(reason.unwrap_or(Code::UnknownError), status, "")),
        };

        Ok(())
    }
}

/// Why a payment of this status can't be verified, or `None` when it can.
fn wrong(status: &str) -> Option<Code> {
    Some(match status.parse().unwrap_or(0) {
        1 | 2 => return None,
        -1 => Code::InProgress,
        -2 | 11 => Code::GatewayError,
        3 => Code::Canceled,
        15 | 16 | 18 => Code::InvalidState,
        4..=21 => Code::NotPaid,
        _ => Code::UnknownError,
    })
}

fn track_id(payment: &Payment) -> Value {
    json!({ "trackId": payment.token.parse::<i64>().unwrap_or(0) })
}

impl Zibal {
    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<Response> {
        self.send(client, "inquiry", track_id(payment)).await
    }

    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["merchant"] = json!(self.merchant);
        let res = client
            .send(Request::post(format!("https://gateway.zibal.ir/v1/{method}")).json(body))
            .await?;
        let result = res.text(["result"]);
        if result == "100" || (method == "verify" && result == "201") {
            return Ok(res);
        }

        Err(res.failure(code(&result), result, res.text(["message"])))
    }
}
