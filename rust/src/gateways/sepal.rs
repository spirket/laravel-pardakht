use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, same};
use crate::provider::{setting, variable};
use crate::{
    Body, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// [Sepal](https://sepal.ir/docs).
#[derive(Clone, Default)]
pub struct Sepal {
    /// The gateway's name, which its variables start with. Empty is `sepal`.
    pub name: String,
    /// `SEPAL_API_KEY`.
    pub api_key: String,
    /// `SEPAL_SANDBOX`, which pays with no money.
    pub sandbox: bool,
}

/// Sepal's answers have no codes, only these messages.
fn code(message: &str) -> Option<Code> {
    Some(match message {
        "اطلاعات درگاه معتبر نیست" | "کلید وب سرویس معتبر نیست" => {
            Code::InvalidMerchant
        }
        "حساب کاربری درگاه غیرفعال است" | "ترمینال فعال برای این درگاه یافت نشد" => {
            Code::MerchantInactive
        }
        "مبلغ کمتر از حداقل مجاز یا بیش از سقف مجاز است" => Code::AmountOutOfRange,
        "آدرس بازگشت درگاه با آدرس ثبت شده در سیستم مطابقت ندارد" => {
            Code::InvalidCallbackUrl
        }
        "مقدار ip معتبر نیست" => Code::InvalidIp,
        "شماره پرداخت معتبر نیست" | "تراکنش پرداخت آنلاین یافت نشد" => {
            Code::PaymentNotFound
        }
        "شماره فاکتور مطابقت ندارد" => Code::CallbackMismatch,
        "متاسفانه پرداخت تایید نشد" => Code::NotPaid,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Sepal {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(100_000)),
            ..Info::new(&self.name, "sepal", "سپال", Kind::Facilitator)
        }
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
            "callbackUrl": order.callback_url,
            "callbackMethod": "get",
            "invoiceNumber": order.id,
        });
        let optional = [
            ("payerName", &*customer.name),
            ("payerMobile", &customer.mobile),
            ("payerEmail", &customer.email),
            ("description", &order.description),
        ];
        let res = self
            .send(client, "request", fields(body, &optional, &order.extra))
            .await?;
        payment.token = res.text(["paymentNumber"]);
        payment.redirect_url = self.url(&payment.token);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("paymentNumber"), &payment.token, "paymentNumber")?;
            if callback.get("status") != "1" {
                return Err(Error::new(Code::NotPaid, callback.get("status"), ""));
            }
        } else {
            // Without a callback the customer may still be at the bank, which verify doesn't tell.
            let item = self.state(client, payment).await?;
            let state = item.text(["state"]);
            let reason = match state.as_str() {
                "2" | "12" => Some(Code::InProgress),
                "3" => Some(Code::NotPaid),
                "4" => Some(Code::Canceled),
                "9" => Some(Code::VerifyExpired),
                _ => None,
            };
            if let Some(reason) = reason {
                return Err(Error::new(reason, state, item.text(["stateLabel"])));
            }
        }

        let body = json!({ "paymentNumber": payment.token, "invoiceNumber": payment.id });
        let res = self.send(client, "verify", body).await?;
        payment.took(Money::rial(res.int(["amount"])))?;
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["referenceNumber"]);
        payment.card = res.text(["cardNumber"]);
        payment.already_verified = res.is_true(["alreadyVerified"]);

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let item = self.state(client, payment).await?;
        let state = item.text(["state"]);
        payment.status = match state.as_str() {
            "1" => Status::Paid,
            "2" | "12" | "13" => Status::Pending,
            "3" | "9" => Status::Failed,
            "4" => Status::Canceled,
            "7" => Status::Reversed,
            "5" | "6" | "8" | "10" | "11" => Status::Unknown,
            _ => return Err(Error::new(Code::UnknownError, state, item.text(["stateLabel"]))),
        };

        Ok(())
    }
}

impl Sepal {
    fn url(&self, path: &str) -> String {
        let kind = if self.sandbox { "sandbox" } else { "payment" };

        format!("https://payment.sepal.ir/api/v1/{kind}/{path}/")
    }

    async fn state(&self, client: &Client, payment: &Payment) -> Result<Body> {
        let res = self
            .send(client, "state", json!({ "paymentNumber": payment.token }))
            .await?;

        Ok(res.at(["item"]))
    }

    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["apiKey"] = json!(self.api_key);
        let res = client.send(Request::post(self.url(method)).json(body)).await?;
        if res.is_true(["status"]) {
            return Ok(res);
        }
        let message = res.text(["message"]);

        Err(match code(message.trim()) {
            Some(reason) => Error::new(reason, "", message.trim()),
            None => res.failure(None, "", message.trim()),
        })
    }
}
