use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, form, number, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// Sepehr, of Bank Saderat.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Sepehr {
    /// The gateway's name, which its variables start with. Empty is `sepehr`.
    pub name: String,
    /// `SEPEHR_TERMINAL_ID`.
    pub terminal_id: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" => Code::PaymentNotFound,
        "-2" | "-5" => Code::InvalidIp,
        "-3" => Code::GatewayError,
        "-4" => Code::InvalidState,
        "-6" => Code::NotAllowed,
        "-7" => Code::CallbackMismatch,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Sepehr {
    fn info(&self) -> Info {
        Info::new(&self.name, "sepehr", "سپهر صادرات", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.terminal_id, env, &name, "TERMINAL_ID");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "TerminalID": self.terminal_id,
            "InvoiceID": number(&order.id),
            "Amount": order.amount,
            "callbackURL": order.callback_url,
        });
        let optional = [
            ("CellNumber", &*order.customer.mobile),
            ("Payload", &*order.description),
        ];
        let res = send(client, "GetToken", fields(body, &optional, &order.extra)).await?;
        let bank_code = res.text(["Status"]);
        payment.token = res.text(["Accesstoken"]);
        if bank_code != "0" || payment.token.is_empty() {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["Message"])));
        }
        payment.redirect_url = "https://sepehr.shaparak.ir:8080/Pay".to_owned();
        // getMethod brings the customer back with a GET.
        payment.redirect_fields = [
            ("token".to_owned(), payment.token.clone()),
            ("terminalID".to_owned(), self.terminal_id.clone()),
            ("getMethod".to_owned(), "1".to_owned()),
        ]
        .into();

        Ok(())
    }

    /// Sepehr knows the payment only by the receipt of the callback.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("invoiceid"), &number(&payment.id).to_string(), "invoiceid")?;
            let (bank_code, receipt) = (callback.get("respcode"), callback.get("digitalreceipt"));
            if bank_code != "0" || receipt.is_empty() {
                let code = if bank_code == "-1" {
                    Code::Canceled
                } else {
                    Code::NotPaid
                };
                return Err(Error::new(code, bank_code, callback.get("respmsg")));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
            payment.tracking_code = callback.get("rrn").to_owned();
            payment.card = callback.get("cardnumber").to_owned();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let res = self.act(client, "Advice", payment).await?;
        payment.took(Money::rial(res.int(["ReturnId"])))?;
        payment.status = Status::Paid;
        payment.already_verified = res.text(["Status"]).eq_ignore_ascii_case("duplicate");

        Ok(())
    }

    /// Works for a terminal that may do it. Calling it again is no error.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        self.act(client, "Rollback", payment).await?;
        payment.status = Status::Reversed;

        Ok(())
    }
}

impl Sepehr {
    async fn act(&self, client: &Client, path: &str, payment: &Payment) -> Result<Response> {
        let body = json!({ "digitalreceipt": payment.reference, "Tid": self.terminal_id });
        let res = send(client, path, body).await?;
        // ReturnId is the amount, or the code of an error.
        let status = res.text(["Status"]).to_lowercase();
        if (status != "ok" && status != "duplicate") || res.int(["ReturnId"]) <= 0 {
            let bank_code = res.text(["ReturnId"]);
            return Err(res.failure(code(&bank_code), bank_code, res.text(["Message"])));
        }

        Ok(res)
    }
}

async fn send(client: &Client, path: &str, body: Value) -> Result<Response> {
    let url = format!("https://sepehr.shaparak.ir:8081/V1/PeymentApi/{path}");

    client.send(Request::post(url).form(form(body))).await
}
