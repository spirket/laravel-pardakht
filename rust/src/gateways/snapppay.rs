use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{encode, fields, form, same};
use crate::provider::{setting, variable};
use crate::{
    Access, Body, Callback, Client, Code, Eligibility, Error, Gateway, Info, Kind, Money, Order, Payment, Refund,
    Request, Result, Status,
};

/// `SnappPay`, which is paid in installments.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct SnappPay {
    /// The gateway's name, which its variables start with. Empty is `snapppay`.
    pub name: String,
    /// `SNAPPPAY_CLIENT_ID`.
    pub client_id: String,
    /// `SNAPPPAY_CLIENT_SECRET`.
    pub client_secret: String,
    /// `SNAPPPAY_USERNAME`.
    pub username: String,
    /// `SNAPPPAY_PASSWORD`.
    pub password: String,
    /// `SNAPPPAY_URL`, for another server.
    pub url: String,
}

#[async_trait]
impl Gateway for SnappPay {
    fn info(&self) -> Info {
        Info::new(&self.name, "snapppay", "اسنپ‌پی", Kind::PayLater)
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
                .unwrap_or_else(|| "https://api.snapppay.ir".to_owned());
        }

        Ok(())
    }

    fn asks_eligibility(&self) -> bool {
        true
    }

    async fn eligible(&self, client: &Client, amount: Money) -> Result<Eligibility> {
        let request = self.get(&format!("offer/v1/eligible?amount={}", amount.rials()));
        let res = self.send(client, request).await?;

        Ok(Eligibility {
            eligible: res.is_true(["eligible"]),
            title: res.text(["title_message"]),
            description: res.text(["description"]),
        })
    }

    /// The items and the customer's mobile are required.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let mobile = &order.customer.mobile;
        let mut body = cart(order);
        body["mobile"] = json!(
            mobile
                .strip_prefix('0')
                .map_or_else(|| mobile.clone(), |local| format!("+98{local}"))
        );
        body["returnURL"] = json!(order.callback_url);
        body["transactionId"] = json!(order.id);
        let body = fields(body, &[], &order.extra);
        let res = self.send(client, self.post("payment/v1/token", body)).await?;
        payment.token = res.text(["paymentToken"]);
        payment.redirect_url = res.text(["paymentPageUrl"]);

        Ok(())
    }

    /// The status comes first, because it tells whether an earlier verify, whose answer was lost,
    /// did it.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("transactionId"), &payment.id, "transactionId")?;
            if callback.get("state") != "OK" {
                return Err(Error::new(Code::NotPaid, callback.get("state"), ""));
            }
        }
        let status = self.inquire(client, payment).await?;
        payment.tracking_code.clone_from(&payment.id);
        match status {
            Status::Verified | Status::Paid => {
                payment.status = status;
                payment.already_verified = true;
            }
            Status::Pending => {
                self.send(client, self.post("payment/v1/verify", token(payment)))
                    .await?;
                payment.status = Status::Verified;
            }
            _ => return Err(Error::new(Code::NotPaid, status.as_str(), "")),
        }

        Ok(())
    }

    /// Calling it again is no error.
    async fn settle(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let sent = self.send(client, self.post("payment/v1/settle", token(payment))).await;
        if let Err(error) = sent
            && !matches!(self.inquire(client, payment).await, Ok(Status::Paid))
        {
            return Err(error);
        }
        payment.status = Status::Paid;

        Ok(())
    }

    /// Works before the payment is settled.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        self.send(client, self.post("payment/v1/revert", token(payment)))
            .await?;
        payment.status = Status::Reversed;

        Ok(())
    }

    /// Cancels the whole settled payment. For a part of it, use update.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        if refund.amount != payment.amount {
            let message = "SnappPay refunds only a whole payment; use update for a part";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        let res = self
            .send(client, self.post("payment/v1/cancel", token(payment)))
            .await?;
        refund.status = Status::RefundPending;
        refund.tracking_code = res.text(["transactionId"]);

        Ok(())
    }

    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        if self.inquire(client, payment).await? != Status::Refunded {
            return Err(Error::new(Code::RefundNotFound, "", "the payment is not canceled"));
        }
        refund.status = Status::Refunded;

        Ok(())
    }

    /// Lowers a settled payment.
    async fn update(&self, client: &Client, payment: &mut Payment, order: &Order) -> Result<()> {
        let mut body = cart(order);
        body["paymentToken"] = json!(payment.token);
        let body = fields(body, &[], &order.extra);

        self.send(client, self.post("payment/v1/update", body)).await.map(drop)
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        payment.status = self.inquire(client, payment).await?;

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
                "commissionType": 100,
            })
        })
        .collect();

    json!({
        "amount": order.amount,
        "discountAmount": order.discount,
        "externalSourceAmount": 0,
        "paymentMethodTypeDto": "INSTALLMENT",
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

impl SnappPay {
    fn get(&self, path: &str) -> Request {
        Request::get(format!("{}/api/online/{path}", self.url))
    }

    fn post(&self, path: &str, body: Value) -> Request {
        Request::post(format!("{}/api/online/{path}", self.url)).json(body)
    }

    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<Status> {
        let request = self.get(&format!("payment/v1/status?paymentToken={}", encode(&payment.token)));
        let status = self.send(client, request).await?.text(["status"]);

        Ok(match status.as_str() {
            "PENDING" => Status::Pending,
            "VERIFY" => Status::Verified,
            "SETTLE" => Status::Paid,
            "REVERT" => Status::Reversed,
            "CANCEL" => Status::Refunded,
            "FAILED" => Status::Failed,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        })
    }

    /// Returns what is under `response`.
    async fn send(&self, client: &Client, request: Request) -> Result<Body> {
        let access = Access {
            account: &[&self.url, &self.client_id, &self.username],
            login: || self.login(client),
        };
        let res = access.send(client, request).await?;
        if res.is_true(["successful"]) {
            return Ok(res.at(["response"]));
        }

        Err(res.failure(
            None,
            res.text(["errorData", "errorCode"]),
            res.text(["errorData", "message"]),
        ))
    }

    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let body = json!({
            "grant_type": "password",
            "scope": "online-merchant",
            "username": self.username,
            "password": self.password,
        });
        let request = Request::post(format!("{}/api/online/v1/oauth/token", self.url))
            .form(form(body))
            .basic_auth(&self.client_id, &self.client_secret);
        let res = client.send(request).await?;
        let token = res.text(["access_token"]);
        if token.is_empty() {
            return Err(Error::new(
                Code::InvalidCredentials,
                res.text(["error"]),
                res.text(["error_description"]),
            ));
        }

        Ok((token, res.int(["expires_in"])))
    }
}
