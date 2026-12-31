use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{encode, fields, or, same, same_amount};
use crate::provider::{setting, variable};
use crate::{
    Access, Body, Callback, Client, Code, Eligibility, Error, Gateway, Info, Kind, Money, Order, Payment, Refund,
    Request, Result, Status,
};

/// [TorobPay](https://storage.torobpay.com/backend/cpg_documents/TorobPayCPG.pdf), which is paid in
/// installments.
#[derive(Clone, Default)]
pub struct TorobPay {
    /// The gateway's name, which its variables start with. Empty is `torobpay`.
    pub name: String,
    /// `TOROBPAY_CLIENT_ID`.
    pub client_id: String,
    /// `TOROBPAY_CLIENT_SECRET`.
    pub client_secret: String,
    /// `TOROBPAY_USERNAME`.
    pub username: String,
    /// `TOROBPAY_PASSWORD`.
    pub password: String,
    /// `TOROBPAY_URL`, for a test server.
    pub url: String,
}

// TorobPay uses one number for several things, so each call has its own codes.

fn login_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1000" | "1011" | "1023" => Code::InvalidCredentials,
        "1017" => Code::InvalidMerchant,
        "1099" => Code::MerchantInactive,
        _ => return None,
    })
}

fn start_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1000" => Code::InvalidCredentials,
        "1003" => Code::InvalidRequest,
        "1011" => Code::GatewayError,
        "1099" => Code::MerchantInactive,
        _ => return None,
    })
}

fn eligible_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1011" => Code::AmountOutOfRange,
        "1099" => Code::MerchantInactive,
        _ => return None,
    })
}

fn payment_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1000" => Code::InvalidCredentials,
        "1003" => Code::InvalidRequest,
        "1005" | "1007" | "1048" => Code::PaymentNotFound,
        "1016" => Code::NotAllowed,
        "1053" => Code::InvalidState,
        "1099" => Code::MerchantInactive,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for TorobPay {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(200_000)),
            max: Some(Money::rial(1_000_000_000)),
            ..Info::new(&self.name, "torobpay", "ترب‌پی", Kind::PayLater)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.client_id, env, &name, "CLIENT_ID");
        setting(&mut self.client_secret, env, &name, "CLIENT_SECRET");
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");
        if self.url.is_empty() {
            self.url = env
                .get(&variable(&name, "URL"))
                .unwrap_or_else(|| "https://cpg.torobpay.com".to_owned());
        }

        Ok(())
    }

    fn asks_eligibility(&self) -> bool {
        true
    }

    async fn eligible(&self, client: &Client, amount: Money) -> Result<Eligibility> {
        let request = self.get(&format!("offer/v1/eligible?amount={}", amount.rials()));
        let res = self.send(client, eligible_code, request).await?;

        Ok(Eligibility {
            eligible: res.is_true(["eligible"]),
            title: res.text(["title_message"]),
            description: res.text(["description"]),
        })
    }

    /// The items and all of the customer but the email are required.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let mut body = cart(order);
        for (name, value) in [
            ("mobile", order.mobile()),
            ("returnURL", &order.callback_url),
            ("transactionId", &order.id),
            ("address", &customer.address),
            ("postalCode", &customer.postal_code),
            ("customer_full_name", &customer.name),
            ("city", &customer.city),
            ("province", &customer.province),
            ("registration_phone_number", order.mobile()),
        ] {
            body[name] = json!(value);
        }
        let body = fields(body, &[], &order.extra);
        let res = self
            .send(client, start_code, self.post("payment/v1/token", body))
            .await?;
        payment.token = res.text(["paymentToken"]);
        payment.redirect_url = res.text(["paymentPageUrl"]);

        Ok(())
    }

    /// Works for 10 minutes. `TorobPay`'s answer has no amount and a second verify is an error there,
    /// so the status comes first and tells both.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("transactionId"), &payment.id, "transactionId")?;
            if callback.get("state") != "OK" {
                return Err(Error::new(Code::NotPaid, callback.get("state"), ""));
            }
        }
        let mut res = self.inquire(client, payment).await?;
        if res.text(["transactionId"]) != payment.id {
            return Err(Error::new(
                Code::CallbackMismatch,
                "",
                "the token is of another payment",
            ));
        }
        let status = res.text(["status"]);
        let taken = status == "VERIFY" || status == "SETTLE";
        same_amount(res.int(["amount"]), payment, taken)?;

        if status == "REVERT" {
            return Err(Error::new(Code::NotPaid, status, ""));
        }
        payment.already_verified = taken;
        if !payment.already_verified {
            res = self
                .send(client, payment_code, self.post("payment/v1/verify", token(payment)))
                .await?;
        }
        payment.status = if status == "SETTLE" {
            Status::Paid
        } else {
            Status::Verified
        };
        payment.tracking_code = res.text(["transactionId"]);

        Ok(())
    }

    /// `TorobPay` does it by itself after 10 minutes, and calling it again is no error here.
    async fn settle(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let sent = self
            .send(client, payment_code, self.post("payment/v1/settle", token(payment)))
            .await;
        if let Err(error) = sent {
            let settled = error.code == Code::InvalidState
                && self
                    .inquire(client, payment)
                    .await
                    .is_ok_and(|res| res.text(["status"]) == "SETTLE");
            if !settled {
                return Err(error);
            }
        }
        payment.status = Status::Paid;

        Ok(())
    }

    /// Cancels the whole payment. For a part of it, use update.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        if refund.amount != payment.amount {
            let message = "TorobPay refunds only a whole payment; use update for a part";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        let res = self
            .send(client, payment_code, self.post("payment/v1/cancel", token(payment)))
            .await?;
        refund.status = Status::RefundPending;
        refund.tracking_code = res.text(["transactionId"]);

        Ok(())
    }

    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let status = self.inquire(client, payment).await?.text(["status"]);
        refund.status = match status.as_str() {
            "REVERT" => Status::Refunded,
            "PENDING" | "VERIFY" | "SETTLE" => {
                return Err(Error::new(Code::RefundNotFound, "", "the payment is not canceled"));
            }
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }

    /// Works for a settled payment that had no discount.
    async fn update(&self, client: &Client, payment: &mut Payment, order: &Order) -> Result<()> {
        let mut body = cart(order);
        body["paymentToken"] = json!(payment.token);
        let body = fields(body, &[], &order.extra);

        self.send(client, payment_code, self.post("payment/v1/update", body))
            .await
            .map(drop)
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let status = self.inquire(client, payment).await?.text(["status"]);
        payment.status = match status.as_str() {
            "PENDING" => Status::Pending,
            "VERIFY" => Status::Verified,
            "SETTLE" => Status::Paid,
            // The same word is for a payment that failed and one that was canceled.
            "REVERT" if payment.paid() || payment.status == Status::RefundPending => Status::Refunded,
            "REVERT" => Status::Failed,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }
}

/// The fields that a new and an updated payment share.
fn cart(order: &Order) -> Value {
    let items: Vec<_> = order
        .items
        .iter()
        .map(|item| {
            json!({
                "id": item.id,
                "name": item.name,
                "category": item.category,
                "count": item.count,
                "amount": item.price,
            })
        })
        .collect();

    json!({
        "amount": order.amount,
        "discountAmount": order.discount,
        "paymentMethodTypeDto": "ONLINE_CREDIT",
        "cartList": [{
            "cartId": order.id,
            "totalAmount": order.items_total(),
            "taxAmount": order.tax,
            "isTaxIncluded": true,
            "shippingAmount": order.shipping,
            "isShipmentIncluded": true,
            "cartItems": items,
        }],
    })
}

fn token(payment: &Payment) -> Value {
    json!({ "paymentToken": payment.token })
}

impl TorobPay {
    fn get(&self, path: &str) -> Request {
        Request::get(format!("{}/api/online/{path}", self.url))
    }

    fn post(&self, path: &str, body: Value) -> Request {
        Request::post(format!("{}/api/online/{path}", self.url)).json(body)
    }

    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<Body> {
        let request = self.get(&format!("payment/v1/status?paymentToken={}", encode(&payment.token)));

        self.send(client, payment_code, request).await
    }

    /// Returns what is under `response`.
    async fn send(&self, client: &Client, code: fn(&str) -> Option<Code>, request: Request) -> Result<Body> {
        let access = Access {
            account: &[&self.url, &self.client_id, &self.username],
            login: || self.login(client),
        };
        let res = access.send(client, request).await?;
        if res.is_true(["successful"]) {
            return Ok(res.at(["response"]));
        }
        let bank_code = res.text(["error", "code"]);

        Err(res.failure(code(&bank_code), bank_code, res.text(["error", "message"])))
    }

    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let body = json!({ "username": self.username, "password": self.password });
        let request = self
            .post("v1/oauth/token", body)
            .basic_auth(&self.client_id, &self.client_secret);
        let res = client.send(request).await?;
        let token = or(res.text(["access_token"]), || res.text(["response", "access_token"]));
        if !token.is_empty() {
            return Ok((token, 3600));
        }
        let bank_code = res.text(["error", "code"]);

        Err(res.failure(login_code(&bank_code), bank_code, res.text(["error", "message"])))
    }
}
