use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, or, same};
use crate::provider::{setting, variable};
use crate::{
    Access, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result,
    Status,
};

/// Tara, which is paid with the customer's credit.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Tara {
    /// The gateway's name, which its variables start with. Empty is `tara`.
    pub name: String,
    /// `TARA_USERNAME`.
    pub username: String,
    /// `TARA_PASSWORD`.
    pub password: String,
    /// `TARA_SERVICE_ID`, or 101.
    pub service_id: String,
    /// `TARA_URL`, for another server.
    pub url: String,
}

#[async_trait]
impl Gateway for Tara {
    fn info(&self) -> Info {
        Info::new(&self.name, "tara", "تارا", Kind::PayLater)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");
        if self.service_id.is_empty() {
            self.service_id = env
                .get(&variable(&name, "SERVICE_ID"))
                .unwrap_or_else(|| "101".to_owned());
        }
        if self.url.is_empty() {
            self.url = env
                .get(&variable(&name, "URL"))
                .unwrap_or_else(|| "https://pay.tara360.ir".to_owned());
        }

        Ok(())
    }

    /// The items and the customer's mobile are required. Tara also asks for the customer's IP, which
    /// the order's extra can have as `ip`.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let mut items: Vec<_> = order
            .items
            .iter()
            .map(|item| line(&item.id, &item.name, &item.category, item.count, item.price))
            .collect();
        if order.shipping != Money::default() {
            items.push(line("shipping", "هزینه ارسال", "", 1, order.shipping));
        }
        let body = json!({
            "ip": "UNKNOWN",
            "amount": order.amount,
            "mobile": order.customer.mobile,
            "orderId": order.id,
            "callBackUrl": order.callback_url,
            "vat": order.tax,
            "additionalData": or(order.description.clone(), || order.id.clone()),
            "serviceAmountList": [{ "serviceId": self.service_id, "amount": order.amount }],
            "taraInvoiceItemList": items,
        });
        let body = fields(body, &[], &order.extra);
        let ip = body["ip"].as_str().unwrap_or_default().to_owned();
        payment.token = self.send(client, "getToken", body).await?.text(["token"]);
        payment.meta = [("ip".to_owned(), ip)].into();
        payment.redirect_url = format!("{}/pay/api/ipgPurchase", self.url);
        payment.redirect_fields = [
            ("token".to_owned(), payment.token.clone()),
            ("username".to_owned(), self.username.clone()),
        ]
        .into();

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            if !callback.get("token").is_empty() {
                same(callback.get("token"), &payment.token, "token")?;
            }
            if callback.get("result") != "0" {
                return Err(Error::new(Code::NotPaid, callback.get("result"), callback.get("desc")));
            }
        }
        let body = json!({ "ip": payment.meta("ip"), "token": payment.token });
        let res = self.send(client, "purchaseVerify", body).await?;
        if !res.text(["amount"]).is_empty() {
            payment.took(Money::rial(res.int(["amount"])))?;
        }
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["rrn"]);

        Ok(())
    }
}

fn line(id: &str, name: &str, category: &str, count: i64, price: Money) -> Value {
    json!({
        "code": id,
        "name": name,
        "count": count,
        "unit": 5,
        "fee": price,
        "group": "1",
        "groupTitle": if category.is_empty() { "کالاهای عمومی" } else { category },
        "data": "",
    })
}

impl Tara {
    async fn send(&self, client: &Client, path: &str, body: Value) -> Result<Response> {
        let access = Access {
            account: &[&self.url, &self.username],
            login: || self.login(client),
        };
        let request = Request::post(format!("{}/pay/api/{path}", self.url)).json(body);
        let res = access.send(client, request).await?;
        let bank_code = res.text(["result"]);
        if bank_code != "0" {
            return Err(res.failure(None, bank_code, res.text(["description"])));
        }

        Ok(res)
    }

    /// Tara doesn't tell how long a token lives, and a 401 brings a new one.
    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let body = json!({ "username": self.username, "password": self.password });
        let request = Request::post(format!("{}/pay/api/v2/authenticate", self.url)).json(body);
        let res = client.send(request).await?;
        let token = res.text(["accessToken"]);
        if token.is_empty() {
            return Err(Error::new(
                Code::InvalidCredentials,
                res.text(["result"]),
                res.text(["description"]),
            ));
        }

        Ok((token, 1800))
    }
}
