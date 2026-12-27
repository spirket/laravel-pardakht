use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [Aqaye Pardakht](https://aqayepardakht.ir/api/). The pin `sandbox` pays with no money.
#[derive(Clone, Default)]
pub struct AqayePardakht {
    /// The gateway's name, which its variables start with. Empty is `aqayepardakht`.
    pub name: String,
    /// `AQAYEPARDAKHT_PIN`.
    pub pin: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-2" | "-3" | "-4" | "-7" | "-13" | "-17" => Code::InvalidRequest,
        "-5" => Code::AmountOutOfRange,
        "-6" => Code::InvalidMerchant,
        "-8" | "-9" => Code::PaymentNotFound,
        "-10" => Code::AmountMismatch,
        "-11" => Code::MerchantInactive,
        "-12" | "-14" => Code::NotAllowed,
        "-15" | "-16" => Code::InvalidCallbackUrl,
        "0" => Code::NotPaid,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for AqayePardakht {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::toman(1_000)),
            max: Some(Money::toman(400_000_000)),
            toman: true,
            ..Info::new(&self.name, "aqayepardakht", "آقای پرداخت", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.pin, env, &name, "PIN");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "amount": order.amount.tomans(),
            "callback": order.callback_url,
            "callback_method": "GET",
            "invoice_id": order.id,
        });
        let optional = [
            ("mobile", &*order.customer.mobile),
            ("email", &order.customer.email),
            ("description", &order.description),
        ];
        let res = self
            .send(client, "create", fields(body, &optional, &order.extra))
            .await?;
        payment.token = res.text(["transid"]);
        let sandbox = if self.pin == "sandbox" { "sandbox/" } else { "" };
        payment.redirect_url = format!("https://panel.aqayepardakht.ir/startpay/{sandbox}{}", payment.token);

        Ok(())
    }

    /// Its answer has no details, so the tracking code and the card are what the callback says.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("transid"), &payment.token, "transid")?;
            if callback.get("status") != "1" {
                return Err(Error::new(Code::NotPaid, callback.get("status"), ""));
            }
            callback.get("tracking_number").clone_into(&mut payment.tracking_code);
            callback.get("cardnumber").clone_into(&mut payment.card);
        }
        let body = json!({ "amount": payment.amount.tomans(), "transid": payment.token });
        match self.send(client, "verify", body).await {
            Ok(_) => {}
            // The customer may still be at the bank.
            Err(error) if callback.is_none() && error.code == Code::NotPaid => {
                return Err(Error::new(Code::InProgress, "0", ""));
            }
            Err(error) if error.bank_code == "2" => payment.already_verified = true,
            Err(error) => return Err(error),
        }
        payment.status = Status::Paid;
        if payment.tracking_code.is_empty() {
            payment.tracking_code.clone_from(&payment.token);
        }

        Ok(())
    }
}

impl AqayePardakht {
    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["pin"] = json!(self.pin);
        let url = format!("https://panel.aqayepardakht.ir/api/v2/{method}");
        let res = client.send(Request::post(url).json(body)).await?;
        let bank_code = res.text(["code"]);
        if res.text(["status"]) == "success" && (method != "verify" || bank_code == "1") {
            return Ok(res);
        }

        Err(res.failure(code(&bank_code), bank_code, res.text(["message"])))
    }
}
