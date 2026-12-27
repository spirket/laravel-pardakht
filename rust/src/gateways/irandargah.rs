use async_trait::async_trait;
use laravel::config::Env;
use serde_json::json;

use super::{fields, form, same};
use crate::provider::{setting, variable};
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [IranDargah](https://irandargah.com).
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct IranDargah {
    /// The gateway's name, which its variables start with. Empty is `irandargah`.
    pub name: String,
    /// `IRANDARGAH_MERCHANT_ID`.
    pub merchant_id: String,
    /// `IRANDARGAH_SANDBOX`, which pays with no money.
    pub sandbox: bool,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" => Code::Canceled,
        "-2" => Code::InvalidRequest,
        "-10" => Code::AmountOutOfRange,
        "-11" | "-12" | "-21" | "-30" => Code::NotPaid,
        "-13" => Code::DuplicateOrder,
        "-20" | "404" => Code::PaymentNotFound,
        "-22" | "201" => Code::InProgress,
        "-23" | "-31" => Code::GatewayError,
        "403" => Code::InvalidMerchant,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for IranDargah {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(10_000)),
            ..Info::new(&self.name, "irandargah", "ایران درگاه", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant_id, env, &name, "MERCHANT_ID");
        self.sandbox = self.sandbox || env.get(&variable(&name, "SANDBOX")).unwrap_or(false);

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "merchantID": self.merchant_id,
            "amount": order.amount,
            "callbackURL": order.callback_url,
            "orderId": order.id,
        });
        let optional = [
            ("mobile", &*order.customer.mobile),
            ("description", &*order.description),
        ];
        let request = Request::post(format!("{}/payment", self.host()));
        let body = form(fields(body, &optional, &order.extra));
        let res = client.send(request.form(body)).await?;
        if res.text(["status"]) != "200" {
            return Err(failed(&res));
        }
        payment.token = res.text(["authority"]);
        payment.redirect_url = format!("{}/ird/startpay/{}", self.host(), payment.token);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("authority"), &payment.token, "authority")?;
            let bank_code = callback.get("code");
            if bank_code != "100" {
                let code = if bank_code == "-1" {
                    Code::Canceled
                } else {
                    Code::NotPaid
                };
                return Err(Error::new(code, bank_code, callback.get("message")));
            }
        }
        let body = json!({
            "merchantID": self.merchant_id,
            "authority": payment.token,
            "amount": payment.amount,
            "orderId": payment.id,
        });
        let request = Request::post(format!("{}/verification", self.host())).json(body);
        let res = client.send(request).await?;
        // The gateway compares the amount itself. 101 is a payment that an earlier call verified.
        let status = res.text(["status"]);
        if status != "100" && status != "101" {
            return Err(failed(&res));
        }
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["refId"]);
        payment.card = res.text(["cardNumber"]);
        payment.already_verified = status == "101";

        Ok(())
    }
}

fn failed(res: &Response) -> Error {
    let bank_code = res.text(["status"]);

    res.failure(code(&bank_code), bank_code, res.text(["message"]))
}

impl IranDargah {
    fn host(&self) -> &'static str {
        if self.sandbox {
            "https://dargaah.com/sandbox"
        } else {
            "https://dargaah.com"
        }
    }
}
