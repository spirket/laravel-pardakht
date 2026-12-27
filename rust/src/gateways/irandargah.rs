use async_trait::async_trait;
use laravel::config::Env;
use serde_json::json;

use super::{encode, fields, or, same};
use crate::client::hex;
use crate::provider::{setting, variable};
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [IranDargah](https://docs.irandargah.com), with the second version of its API.
#[derive(Clone, Default)]
pub struct IranDargah {
    /// The gateway's name, which its variables start with. Empty is `irandargah`.
    pub name: String,
    /// `IRANDARGAH_TOKEN`.
    pub token: String,
    /// `IRANDARGAH_SANDBOX`, which pays with no money.
    pub sandbox: bool,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" => Code::Canceled,
        "-2" | "-8" | "-9" | "-57" | "-58" | "-60" => Code::InvalidRequest,
        "-3" | "-55" | "-59" => Code::InvalidCallbackUrl,
        "-6" | "-19" | "404" => Code::PaymentNotFound,
        "-10" | "-56" => Code::AmountOutOfRange,
        "-11" | "-12" | "-21" | "-30" | "-32" => Code::NotPaid,
        "-13" => Code::DuplicateOrder,
        "-14" | "-33" => Code::InvalidState,
        "-22" => Code::InProgress,
        "-23" | "405" => Code::GatewayError,
        "-31" => Code::UnknownResult,
        "-50" | "-51" => Code::InvalidCredentials,
        "-52" => Code::InvalidIp,
        "-53" | "451" | "452" => Code::MerchantInactive,
        "-54" => Code::TooManyRequests,
        "-61" | "403" => Code::InvalidMerchant,
        "-99" | "-102" => Code::NotAllowed,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for IranDargah {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(100_000)),
            max: Some(Money::rial(4_000_000_000)),
            ..Info::new(&self.name, "irandargah", "ایران درگاه", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.token, env, &name, "TOKEN");
        self.sandbox = self.sandbox || env.get(&variable(&name, "SANDBOX")).unwrap_or(false);

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "amount": order.amount,
            "order_id": order.id,
            "callback_url": order.callback_url,
            "action": "GET", // how the customer comes back
        });
        let optional = [
            ("mobile", &*order.customer.mobile),
            ("description", &*order.description),
        ];
        let request = Request::post(self.url("payments"))
            .header("Idempotency-Key", hex(&rand::random::<[u8; 16]>()))
            .json(fields(body, &optional, &order.extra));
        let res = self.send(client, request).await?;
        payment.token = res.text(["data", "transaction", "authority"]);
        payment.redirect_url = res.text(["data", "transaction", "gateway_url"]);

        Ok(())
    }

    /// A second verify gets the same answer as the first.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("authority"), &payment.token, "authority")?;
            let bank_code = callback.get("status_code");
            if bank_code != "201" && bank_code != "100" {
                let code = if bank_code == "-1" {
                    Code::Canceled
                } else {
                    Code::NotPaid
                };
                return Err(Error::new(code, bank_code, callback.get("message")));
            }
            payment.card = callback.get("card_pan").to_owned();
        }
        let body = json!({ "authority": payment.token, "amount": payment.amount, "order_id": payment.id });
        let request = Request::post(self.url("verifications")).json(body);
        let res = self.send(client, request).await?;
        payment.took(Money::rial(res.int(["data", "verification", "amount"])))?;
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["data", "verification", "ref_id"]);

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let path = format!("payments/{}", encode(&payment.token));
        let res = self.send(client, Request::get(self.url(&path))).await?;
        let status = res.text(["data", "transaction", "status"]);
        payment.status = match status.as_str() {
            "completed" => Status::Paid,
            "pending" => Status::Pending,
            "cancelled" => Status::Canceled,
            "failed" | "timeout" => Status::Failed,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }
}

impl IranDargah {
    fn url(&self, path: &str) -> String {
        let host = if self.sandbox { "sandbox" } else { "ipg" };

        format!("https://{host}.irandargah.com/v2/{path}")
    }

    async fn send(&self, client: &Client, request: Request) -> Result<Response> {
        let res = client.send(request.token(&self.token)).await?;
        // A payment that is not finished has no success, and no error.
        if res.is_true(["success"]) || !res.text(["data", "transaction", "status"]).is_empty() {
            return Ok(res);
        }
        let bank_code = or(res.text(["error", "code"]), || {
            or(res.text(["code"]), || res.text(["status_code"]))
        });
        let message = or(res.text(["error", "message"]), || res.text(["message"]));

        Err(res.failure(code(&bank_code), bank_code, message))
    }
}
