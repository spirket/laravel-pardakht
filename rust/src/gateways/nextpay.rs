use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, form, same};
use crate::provider::setting;
use crate::{Callback, Client, Code, Gateway, Info, Kind, Order, Payment, Request, Response, Result, Status};

/// [NextPay](https://nextpay.org/nx/docs).
#[derive(Clone, Default)]
pub struct NextPay {
    /// The gateway's name, which its variables start with. Empty is `nextpay`.
    pub name: String,
    /// `NEXTPAY_API_KEY`.
    pub api_key: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-3" => Code::InProgress,
        "-2" => Code::NotPaid,
        "-4" => Code::Canceled,
        "-20" | "-21" | "-22" | "-23" | "-26" | "-27" | "-28" | "-29" | "-46" | "-60" | "-61" | "-62" | "-63"
        | "-64" | "-65" | "-66" | "-67" | "-68" | "-69" | "-70" | "-71" => Code::InvalidRequest,
        "-24" => Code::AmountMismatch,
        "-25" | "-49" | "-90" => Code::InvalidState,
        "-30" => Code::AmountOutOfRange,
        "-31" | "-40" | "-43" | "-45" | "-52" => Code::MerchantInactive,
        "-32" | "-73" => Code::InvalidCallbackUrl,
        "-33" | "-35" | "-39" | "-47" => Code::InvalidCredentials,
        "-34" | "-37" | "-38" => Code::PaymentNotFound,
        "-42" | "-44" | "-72" => Code::GatewayError,
        "-48" | "-94" => Code::NotAllowed,
        "-50" | "-51" => Code::InvalidMerchant,
        "-91" | "-92" | "-93" => Code::RefundFailed,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for NextPay {
    fn info(&self) -> Info {
        Info::new(&self.name, "nextpay", "نکست‌پی", Kind::Facilitator)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "order_id": order.id,
            "amount": order.amount,
            "currency": "IRR",
            "callback_uri": order.callback_url,
        });
        let optional = [
            ("customer_phone", &*order.customer.mobile),
            ("payer_name", &order.customer.name),
            ("payer_desc", &order.description),
        ];
        let res = self
            .send(client, "token", "-1", fields(body, &optional, &order.extra))
            .await?;
        payment.token = res.text(["trans_id"]);
        payment.redirect_url = format!("https://nextpay.org/nx/gateway/payment/{}", payment.token);

        Ok(())
    }

    /// Works for 10 minutes. The callback doesn't tell how it went, so NextPay is always asked.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("trans_id"), &payment.token, "trans_id")?;
        }
        let res = self.send(client, "verify", "0", transaction(payment)).await?;
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["Shaparak_Ref_Id"]);
        payment.card = res.text(["card_holder"]);

        Ok(())
    }

    /// Works for 20 minutes after verify.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let mut body = transaction(payment);
        body["refund_request"] = json!("yes_money_back");
        self.send(client, "verify", "-90", body).await?;
        payment.status = Status::Reversed;

        Ok(())
    }
}

fn transaction(payment: &Payment) -> Value {
    json!({ "trans_id": payment.token, "amount": payment.amount, "currency": "IRR" })
}

impl NextPay {
    /// Returns the answer when its code is `ok`, which differs per call.
    async fn send(&self, client: &Client, method: &str, ok: &str, mut body: Value) -> Result<Response> {
        body["api_key"] = json!(self.api_key);
        let request = Request::post(format!("https://nextpay.org/nx/gateway/{method}")).form(form(body));
        let res = client.send(request).await?;
        let bank_code = res.text(["code"]);
        if bank_code == ok {
            return Ok(res);
        }

        Err(res.failure(code(&bank_code), bank_code, res.text(["message"])))
    }
}
