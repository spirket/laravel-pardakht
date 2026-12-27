use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{encode, fields, or, same};
use crate::provider::setting;
use crate::{
    Body, Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Request, Response, Result, Status,
};

/// [PayPing](https://docs.payping.ir). Reverse needs `isReversible` in the order's `extra`.
#[derive(Clone, Default)]
pub struct PayPing {
    /// The gateway's name, which its variables start with. Empty is `payping`.
    pub name: String,
    /// `PAYPING_TOKEN`.
    pub token: String,
}

const HOST: &str = "https://api.payping.ir/v3/";

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "101" | "107" | "113" | "133" | "169" => Code::InvalidRequest,
        "102" | "111" | "168" => Code::MerchantInactive,
        "103" => Code::InvalidCredentials,
        "104" | "167" => Code::AmountOutOfRange,
        "105" => Code::InvalidCallbackUrl,
        "106" | "108" | "114" | "130" => Code::GatewayError,
        "109" | "155" | "156" => Code::UnknownResult,
        "112" => Code::NotAllowed,
        "115" | "126" | "131" | "132" | "171" => Code::InvalidState,
        "121" => Code::NotPaid,
        "122" => Code::PaymentNotFound,
        "127" => Code::Canceled,
        "134" => Code::RefundNotAllowed,
        "135" => Code::RefundExpired,
        "137" => Code::AmountMismatch,
        "166" => Code::InvalidIp,
        "170" => Code::VerifyExpired,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for PayPing {
    fn info(&self) -> Info {
        Info {
            toman: true,
            ..Info::new(&self.name, "payping", "پی‌پینگ", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.token, env, &name, "TOKEN");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let identity = or(order.mobile().to_owned(), || customer.email.clone());
        let body = json!({
            "amount": order.amount.tomans(),
            "returnUrl": order.callback_url,
            "clientRefId": order.id,
        });
        let optional = [
            ("payerIdentity", &*identity),
            ("payerName", &customer.name),
            ("description", &order.description),
        ];
        let mut body = fields(body, &optional, &order.extra);
        if !order.payer.national_code.is_empty() {
            body["nationalCode"] = json!(order.payer.national_code);
        }
        let res = self.send(client, "pay", body).await?;
        if !res.ok() {
            return Err(failure(&res));
        }
        payment.token = res.text(["paymentCode"]);
        payment.redirect_url = res.text(["url"]);

        Ok(())
    }

    /// Works for 10 minutes. It needs the `paymentRefId` that only the callback has, and keeps it
    /// in the payment's `meta` for the next time.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            let data = Body::parse(callback.get("data"));
            let paid = callback.get("status") == "1";
            let payment_code = data.text(["paymentCode"]);
            if paid || !payment_code.is_empty() {
                same(&payment_code, &payment.token, "paymentCode")?;
            }
            if !paid {
                let bank_code = callback.get("errorCode");
                return Err(Error::new(code(bank_code).unwrap_or(Code::NotPaid), bank_code, ""));
            }
            payment.meta = [("payment_ref_id".to_owned(), data.text(["paymentRefId"]))].into();
            payment.card = data.text(["cardNumber"]);
        }
        if payment.meta("payment_ref_id").is_empty() {
            let message = "PayPing can't verify a payment without its callback";
            return Err(Error::new(Code::InProgress, "", message));
        }

        let mut body = reference(payment);
        body["amount"] = json!(payment.amount.tomans());
        let res = self.send(client, "pay/verify", body).await?;
        let bank_code = res.text(["metaData", "code"]);
        if bank_code == "110" || bank_code == "123" {
            payment.already_verified = true;
        } else if res.status == 202 || res.status == 502 {
            // The bank has not answered PayPing yet.
            let bank_code = or(bank_code, || res.text(["status"]));
            return Err(Error::new(Code::UnknownResult, bank_code, res.text(["title"])));
        } else if !res.ok() {
            return Err(failure(&res));
        }
        let told = res.has(["amount"]) || res.has(["paymentRefId"]) || res.has(["cardNumber"]);
        if !payment.already_verified && !told {
            let message = "the answer has nothing of the payment";
            return Err(Error::new(Code::UnknownResult, "", message));
        }
        payment.status = Status::Paid;
        payment.tracking_code = payment.meta("payment_ref_id").to_owned();
        payment.card = or(res.text(["cardNumber"]), || payment.card.clone());
        payment.card_hash = res.text(["cardHashPan"]);

        Ok(())
    }

    /// Works for 30 minutes.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let res = self.send(client, "pay/reverse", reference(payment)).await?;
        if !res.ok() {
            return Err(failure(&res));
        }
        payment.status = Status::Reversed;

        Ok(())
    }

    /// `PayPing`'s documentation explains only the status of a paid payment.
    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let request = Request::get(format!("{HOST}report/{}", encode(&payment.token)));
        let res = client.send(request.token(&self.token)).await?;
        if res.status == 404 {
            return Err(Error::new(Code::PaymentNotFound, "404", ""));
        }
        if !res.ok() {
            return Err(failure(&res));
        }
        let status = res.text(["paymentStatus"]);
        payment.status = if !res.text(["reverse", "reversedOn"]).is_empty() {
            Status::Reversed
        } else if status == "25" {
            Status::Paid
        } else {
            let message = "PayPing doesn't explain this status";
            return Err(Error::new(Code::UnknownError, status, message));
        };

        Ok(())
    }
}

fn reference(payment: &Payment) -> Value {
    json!({ "paymentRefId": payment.meta("payment_ref_id"), "paymentCode": payment.token })
}

fn failure(res: &Response) -> Error {
    let errors = res.list(["metaData", "errors"]);
    let message = errors
        .first()
        .map_or_else(|| res.text(["title"]), |error| error.text(["message"]));
    let bank_code = res.text(["metaData", "code"]);

    res.failure(code(&bank_code), bank_code, message)
}

impl PayPing {
    async fn send(&self, client: &Client, path: &str, body: Value) -> Result<Response> {
        let request = Request::post(format!("{HOST}{path}")).token(&self.token).json(body);

        client.send(request).await
    }
}
