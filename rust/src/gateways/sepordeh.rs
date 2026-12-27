use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, form, same};
use crate::provider::{setting, variable};
use crate::{Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Request, Response, Result, Status};

/// [Sepordeh](https://sepordeh.com/webservice/).
#[derive(Clone, Default)]
pub struct Sepordeh {
    /// The gateway's name, which its variables start with. Empty is `sepordeh`.
    pub name: String,
    /// `SEPORDEH_MERCHANT_ID`.
    pub merchant_id: String,
    /// `SEPORDEH_SANDBOX`, which pays with no money.
    pub sandbox: bool,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "400" => Code::InvalidRequest,
        "401" => Code::InvalidCredentials,
        "403" => Code::NotAllowed,
        "404" => Code::PaymentNotFound,
        "500" | "503" => Code::GatewayError,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Sepordeh {
    fn info(&self) -> Info {
        Info {
            toman: true,
            ..Info::new(&self.name, "sepordeh", "سپرده", Kind::Facilitator)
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
            "amount": order.amount.tomans(),
            "callback": order.callback_url,
            "orderId": order.id,
        });
        let optional = [("phone", &*order.customer.mobile), ("description", &*order.description)];
        let res = self.send(client, "add", fields(body, &optional, &order.extra)).await?;
        payment.token = res.text(["information", "invoice_id"]);
        if res.text(["status"]) != "200" || payment.token.is_empty() {
            return Err(failed(&res));
        }
        payment.redirect_url = format!("{}pay/id:{}", self.host(), payment.token);

        Ok(())
    }

    /// Asks for the money, with the receipt that only the callback has. The answer has no amount, so
    /// its invoice must be the one of this payment.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("orderId"), &payment.id, "orderId")?;
            let receipt = callback.get("authority");
            if receipt.is_empty() {
                return Err(Error::new(Code::NotPaid, "", "the callback has no authority"));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let res = self
            .send(client, "verify", json!({ "authority": payment.reference }))
            .await?;
        // 101 is a payment that an earlier call verified.
        let status = res.text(["status"]);
        if status != "200" && status != "101" {
            return Err(failed(&res));
        }
        if res.text(["information", "invoice_id"]) != payment.token {
            return Err(Error::new(
                Code::CallbackMismatch,
                "",
                "the receipt is of another invoice",
            ));
        }
        payment.status = Status::Paid;
        payment.tracking_code.clone_from(&payment.token);
        payment.card = res.text(["information", "card"]);
        payment.already_verified = status == "101";

        Ok(())
    }

    /// Knows the payments of the last 24 hours.
    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let body = json!({ "id": payment.token, "invoice_id": payment.token });
        let res = self.send(client, "get", body).await?;
        if res.text(["status"]) != "200" {
            return Err(failed(&res));
        }
        let status = res.text(["information", "status_id"]);
        payment.status = match status.as_str() {
            "0" | "2" => Status::Pending,
            "1" => Status::Paid,
            "3" => Status::Reversed,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }
}

fn failed(res: &Response) -> Error {
    let bank_code = res.text(["status"]);

    res.failure(code(&bank_code), bank_code, res.text(["message"]))
}

impl Sepordeh {
    fn host(&self) -> &'static str {
        if self.sandbox {
            "https://sandbox.sepordeh.com/merchant/invoices/"
        } else {
            "https://api.sepordeh.com/merchant/invoices/"
        }
    }

    async fn send(&self, client: &Client, path: &str, mut body: Value) -> Result<Response> {
        body["merchant"] = json!(self.merchant_id);

        let url = format!("{}{path}/", self.host());

        client.send(Request::post(url).form(form(body))).await
    }
}
