use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, or, same};
use crate::provider::{setting, variable};
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [ParsPal](https://developer.parspal.com).
#[derive(Clone, Default)]
pub struct ParsPal {
    /// The gateway's name, which its variables start with. Empty is `parspal`.
    pub name: String,
    /// `PARSPAL_API_KEY`.
    pub api_key: String,
    /// `PARSPAL_SANDBOX`, which pays with no money.
    pub sandbox: bool,
}

/// The numbers of a failed request and the words of a failed verify.
fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-2" | "-1" | "UNAUTHORIZED" | "INVALID_APIKEY" => Code::InvalidCredentials,
        "1" => Code::AmountOutOfRange,
        "2" => Code::InvalidCallbackUrl,
        "3" | "30" | "BAD_REQUEST" | "INVALID_DATA" => Code::InvalidRequest,
        "4" | "INVALID_IP" => Code::InvalidIp,
        "10" | "11" | "12" | "INACTIVE_GATEWAY" | "BLOCKED_GATEWAY" | "NOTREADY_GATEWAY" => Code::MerchantInactive,
        "20" | "SERVICE_NOT_AVAILABLE" => Code::GatewayError,
        "INVALID_RECEIPT_NUMBER" => Code::PaymentNotFound,
        "AMOUNT_NOT_MATCH" => Code::AmountMismatch,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for ParsPal {
    fn info(&self) -> Info {
        Info::new(&self.name, "parspal", "پارس‌پال", Kind::Facilitator)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");
        self.sandbox = self.sandbox || env.get(&variable(&name, "SANDBOX")).unwrap_or(false);

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let body = json!({
            "amount": order.amount,
            "return_url": order.callback_url,
            "order_id": order.id,
            "description": order.description,
            "payer": { "name": customer.name, "mobile": customer.mobile, "email": customer.email },
        });
        let res = self.send(client, "request", fields(body, &[], &order.extra)).await?;
        if res.text(["status"]) != "ACCEPTED" {
            return Err(failed(&res));
        }
        payment.token = res.text(["payment_id"]);
        payment.redirect_url = res.text(["link"]);

        Ok(())
    }

    /// Asks for the money, with the receipt that only the callback has.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("order_id"), &payment.id, "order_id")?;
            let status = callback.get("status");
            match status {
                "100" => {}
                "77" | "99" => return Err(Error::new(Code::Canceled, status, "")),
                _ => return Err(Error::new(Code::NotPaid, status, "")),
            }
            let receipt = callback.get("receipt_number");
            if receipt.is_empty() {
                return Err(Error::new(Code::NotPaid, "", "the callback has no receipt_number"));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let body = json!({ "amount": payment.amount, "receipt_number": payment.reference });
        let res = self.send(client, "verify", body).await?;
        let status = res.text(["status"]);
        if status != "SUCCESSFUL" && status != "VERIFIED" {
            return Err(failed(&res));
        }
        if status == "SUCCESSFUL" || !res.text(["paid_amount"]).is_empty() {
            payment.took(Money::rial(res.int(["paid_amount"])))?;
        }
        payment.status = Status::Paid;
        payment.tracking_code.clone_from(&payment.reference);
        payment.already_verified = status == "VERIFIED";

        Ok(())
    }

    /// A payment that is not verified is pending, whether the customer paid or not.
    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let body = json!({ "payment_id": payment.token, "amount": payment.amount });
        let res = self.send(client, "inquiry", body).await?;
        if res.text(["status"]) != "ACCEPTED" {
            return Err(failed(&res));
        }
        payment.status = if res.is_true(["is_verified"]) {
            Status::Paid
        } else {
            Status::Pending
        };

        Ok(())
    }
}

fn failed(res: &Response) -> Error {
    let bank_code = or(res.text(["error_code"]), || res.text(["status"]));

    res.failure(code(&bank_code), bank_code, res.text(["message"]))
}

impl ParsPal {
    fn host(&self) -> &'static str {
        if self.sandbox {
            "https://sandbox.api.parspal.com"
        } else {
            "https://api.parspal.com"
        }
    }

    async fn send(&self, client: &Client, path: &str, body: Value) -> Result<Response> {
        let url = format!("{}/v1/payment/{path}", self.host());

        client
            .send(Request::post(url).json(body).header("ApiKey", &self.api_key))
            .await
    }
}
