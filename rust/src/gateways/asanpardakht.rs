use async_trait::async_trait;
use laravel::config::Env;
use serde_json::json;

use super::{encode, fields, number, or, same_amount, tehran};
use crate::provider::setting;
use crate::{Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Request, Response, Result, Status};

/// [Asan Pardakht](https://asanpardakht.ir/technical-documents) (AP).
#[derive(Clone, Default)]
pub struct AsanPardakht {
    /// The gateway's name, which its variables start with. Empty is `asanpardakht`.
    pub name: String,
    /// `ASANPARDAKHT_USERNAME`.
    pub username: String,
    /// `ASANPARDAKHT_PASSWORD`.
    pub password: String,
    /// `ASANPARDAKHT_MERCHANT_CONFIG_ID`.
    pub merchant_config_id: String,
}

fn start_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "400" | "469" | "470" | "475" | "476" | "477" | "478" | "479" | "480" | "481" | "482" | "483" | "485"
        | "491" | "492" | "494" | "495" => Code::InvalidRequest,
        "401" | "473" => Code::InvalidCredentials,
        "412" | "449" | "484" => Code::GatewayError,
        "471" | "487" => Code::NotAllowed,
        "474" => Code::InvalidIp,
        "486" => Code::AmountOutOfRange,
        "488" => Code::InvalidCallbackUrl,
        "489" => Code::DuplicateOrder,
        "490" | "577" => Code::MerchantInactive,
        "571" => Code::InvalidMerchant,
        _ => return None,
    })
}

fn result_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "401" => Code::InvalidCredentials,
        "471" => Code::InvalidMerchantOrIp,
        "472" => Code::NotPaid,
        "571" => Code::GatewayError,
        _ => return None,
    })
}

/// Of Verify, Settlement, Cancel, and Reverse. What 473 to 476 mean is in each call.
fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "400" => Code::InvalidRequest,
        "401" => Code::InvalidCredentials,
        "471" => Code::NotPaid,
        "472" | "473" | "474" | "475" | "476" | "478" => Code::InvalidState,
        "477" => Code::InvalidMerchantOrIp,
        "572" => Code::PaymentNotFound,
        "573" => Code::GatewayError,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for AsanPardakht {
    fn info(&self) -> Info {
        Info::new(&self.name, "asanpardakht", "آسان پرداخت", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");
        setting(&mut self.merchant_config_id, env, &name, "MERCHANT_CONFIG_ID");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "serviceTypeId": 1,
            "merchantConfigurationId": self.merchant_config_id,
            "localInvoiceId": number(&order.id),
            "amountInRials": order.amount,
            "localDate": tehran("%Y%m%d %H%M%S"),
            "callbackURL": order.callback_url,
            "additionalData": order.description,
            "paymentId": "0",
        });
        let request = Request::post(url("Token")).json(fields(body, &[], &order.extra));
        let res = self.send(client, request).await?;
        check(&res, start_code)?;
        payment.token = res.text([]);
        payment.redirect_url = "https://asan.shaparak.ir".to_owned();
        payment.redirect_fields = [("RefId".to_owned(), payment.token.clone())].into();
        if !order.mobile().is_empty() {
            let mobile = order.mobile().to_owned();
            payment.redirect_fields.insert("mobileap".to_owned(), mobile);
        }

        Ok(())
    }

    /// Asks what the customer paid, and then for the money. The callback tells nothing that the
    /// gateway doesn't. Without settle after it, the money goes back.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        let path = format!(
            "TranResult?merchantConfigurationId={}&localInvoiceId={}",
            encode(&self.merchant_config_id),
            number(&payment.id)
        );
        let res = self.send(client, Request::get(url(&path))).await?;
        if res.status == 472 && callback.is_none() {
            return Err(Error::new(Code::InProgress, "472", res.text([])));
        }
        check(&res, result_code)?;
        if !res.has(["amount"]) {
            return Err(Error::new(Code::UnknownError, "", "the answer has no amount"));
        }
        same_amount(res.int(["amount"]), payment)?;
        payment.reference = res.text(["payGateTranID"]);
        payment.tracking_code = res.text(["rrn"]);
        payment.card = res.text(["cardNumber"]);

        let status = self
            .act(client, "Verify", payment, &[472, 473, 475], &[474, 476, 478])
            .await?;
        payment.status = if status == 473 || status == 475 {
            Status::Paid
        } else {
            Status::Verified
        };
        payment.already_verified = status != 200;

        Ok(())
    }

    /// Works for 3 hours. Calling it again is no error.
    async fn settle(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        self.act(client, "Settlement", payment, &[474, 476], &[473, 475])
            .await?;
        payment.status = Status::Paid;

        Ok(())
    }

    /// Works before the payment is settled. A verified payment has another call than the others.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let done = [472, 474, 476, 479];
        if self.act(client, "Cancel", payment, &done, &[]).await? == 472 {
            self.act(client, "Reverse", payment, &[473, 475], &[]).await?;
        }
        payment.status = Status::Reversed;

        Ok(())
    }
}

fn url(path: &str) -> String {
    format!("https://ipgrest.asanpardakht.ir/v1/{path}")
}

/// Asan Pardakht's codes are HTTP statuses, and each call has its own.
fn check(res: &Response, code: fn(&str) -> Option<Code>) -> Result<()> {
    if res.ok() {
        return Ok(());
    }
    let bank_code = res.status.to_string();

    let message = or(res.text(["message"]), || res.text([]));

    Err(res.failure(code(&bank_code), bank_code, message))
}

impl AsanPardakht {
    /// `done` has the statuses of what an earlier call did, and `reversed` those of a payment that goes
    /// back.
    async fn act(&self, client: &Client, path: &str, payment: &Payment, done: &[u16], reversed: &[u16]) -> Result<u16> {
        let transaction: i64 = payment.reference.parse().unwrap_or_default();
        let body = json!({ "merchantConfigurationId": self.merchant_config_id, "payGateTranId": transaction });
        let res = self.send(client, Request::post(url(path)).json(body)).await?;
        if reversed.contains(&res.status) {
            check(&res, |_| Some(Code::NotPaid))?;
        } else if !done.contains(&res.status) {
            check(&res, code)?;
        }

        Ok(res.status)
    }

    async fn send(&self, client: &Client, request: Request) -> Result<Response> {
        client
            .send(request.header("usr", &self.username).header("pwd", &self.password))
            .await
    }
}
