use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, form, number, or, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [BitPay.ir](https://bitpay.ir).
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct BitPay {
    /// The gateway's name, which its variables start with. Empty is `bitpay`.
    pub name: String,
    /// `BITPAY_API_KEY`.
    pub api_key: String,
}

const HOST: &str = "https://bitpay.ir/payment/";

fn start_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" => Code::InvalidCredentials,
        "-2" => Code::AmountOutOfRange,
        "-3" => Code::InvalidCallbackUrl,
        "-4" => Code::InvalidMerchant,
        "-5" => Code::GatewayError,
        _ => return None,
    })
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" => Code::InvalidCredentials,
        "-2" | "-3" => Code::InvalidRequest,
        "-4" => Code::NotPaid,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for BitPay {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(1_000)),
            ..Info::new(&self.name, "bitpay", "بیت‌پی", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");

        Ok(())
    }

    /// The answer is only a number: the payment's, or an error's below zero.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let body = json!({
            "amount": order.amount,
            "redirect": order.callback_url,
            "factorId": number(&order.id),
        });
        let optional = [
            ("name", &*customer.name),
            ("email", &*customer.email),
            ("description", &*order.description),
        ];
        let res = self
            .send(client, "gateway-send", fields(body, &optional, &order.extra))
            .await?;
        let answer = res.text([]);
        if res.int([]) <= 0 {
            return Err(res.failure(start_code(&answer), answer, ""));
        }
        payment.redirect_url = format!("{HOST}gateway-{answer}-get");
        payment.token = answer;

        Ok(())
    }

    /// Asks for the money, with the receipt that only the callback has.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("id_get"), &payment.token, "id_get")?;
            let receipt = callback.get("trans_id");
            if receipt.is_empty() {
                return Err(Error::new(Code::NotPaid, "", "the callback has no trans_id"));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let body = json!({ "id_get": payment.token, "trans_id": payment.reference, "json": 1 });
        let res = self.send(client, "gateway-result-second", body).await?;
        // 11 is a payment that an earlier call verified.
        let bank_code = or(res.text(["status"]), || res.text([]));
        if bank_code != "1" && bank_code != "11" {
            return Err(res.failure(code(&bank_code), bank_code, ""));
        }
        if bank_code == "1" || !res.text(["amount"]).is_empty() {
            payment.took(Money::rial(res.int(["amount"])))?;
        }
        payment.status = Status::Paid;
        payment.tracking_code.clone_from(&payment.reference);
        payment.card = res.text(["cardNum"]);
        payment.already_verified = bank_code == "11";

        Ok(())
    }
}

impl BitPay {
    async fn send(&self, client: &Client, path: &str, mut body: Value) -> Result<Response> {
        body["api"] = json!(self.api_key);

        client
            .send(Request::post(format!("{HOST}{path}")).form(form(body)))
            .await
    }
}
