use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, PayerCheck, Payment, Request, Response, Result,
    Status,
};

/// [NovinoPay](https://novinopay.com/docs). The merchant `test` pays with no money.
#[derive(Clone, Default)]
pub struct NovinoPay {
    /// The gateway's name, which its variables start with. Empty is `novinopay`.
    pub name: String,
    /// `NOVINOPAY_MERCHANT_ID`.
    pub merchant_id: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-106" | "-107" | "-117" => Code::InvalidRequest,
        "-101" => Code::InvalidMerchant,
        "-102" => Code::InvalidIp,
        "-103" => Code::InvalidCallbackUrl,
        "-104" | "-105" => Code::AmountOutOfRange,
        "-108" => Code::GatewayError,
        "-109" => Code::PaymentNotFound,
        "-110" => Code::AmountMismatch,
        "-111" => Code::InProgress,
        "-112" | "-116" => Code::NotPaid,
        "-113" | "-115" => Code::VerifyExpired,
        "-114" => Code::InvalidState,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for NovinoPay {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(20_000)),
            max: Some(Money::rial(4_000_000_000)),
            payer_checks: vec![PayerCheck::Card],
            ..Info::new(&self.name, "novinopay", "نوینو", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant_id, env, &name, "MERCHANT_ID");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let body = json!({
            "amount": order.amount,
            "callback_url": order.callback_url,
            "callback_method": "GET",
            "invoice_id": order.id,
        });
        let optional = [
            ("description", &*order.description),
            ("name", &customer.name),
            ("mobile", order.mobile()),
            ("email", &customer.email),
        ];
        let mut body = fields(body, &optional, &order.extra);
        if let Some(card) = order.payer.card() {
            body["card_pan"] = json!(card);
        }
        let res = self.send(client, "request", body).await?;
        payment.token = res.text(["data", "authority"]);
        payment.redirect_url = res.text(["data", "payment_url"]);

        Ok(())
    }

    /// Works for 10 minutes.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("Authority"), &payment.token, "Authority")?;
            if callback.get("PaymentStatus") != "OK" {
                return Err(Error::new(Code::NotPaid, callback.get("PaymentStatus"), ""));
            }
        }
        let body = json!({ "amount": payment.amount, "authority": payment.token });
        let res = self.send(client, "verification", body).await?;
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["data", "ref_id"]);
        payment.reference = res.text(["data", "trans_id"]);
        payment.card = res.text(["data", "card_pan"]);
        payment.already_verified = res.text(["status"]) == "101";

        Ok(())
    }
}

impl NovinoPay {
    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["merchant_id"] = json!(self.merchant_id);
        let url = format!("https://api.novinopay.com/payment/ipg/v2/{method}");
        let res = client.send(Request::post(url).json(body)).await?;
        let status = res.text(["status"]);
        if status == "100" || (method == "verification" && status == "101") {
            return Ok(res);
        }

        Err(res.failure(code(&status), status, res.text(["message"])))
    }
}
