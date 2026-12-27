use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use laravel::config::Env;
use serde_json::{Value, json};
use sha2::Sha512;

use super::{encode, fields, same};
use crate::client::hex;
use crate::provider::setting;
use crate::{Body, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Result, Status};

/// [PayStar](https://docs.paystar.ir/docs/gateway).
#[derive(Clone, Default)]
pub struct PayStar {
    /// The gateway's name, which its variables start with. Empty is `paystar`.
    pub name: String,
    /// `PAYSTAR_GATEWAY_ID`.
    pub gateway_id: String,
    /// `PAYSTAR_SIGN_KEY`.
    pub sign_key: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-7" => Code::InvalidRequest,
        "-2" => Code::MerchantInactive,
        "-3" => Code::DuplicateOrder,
        "-4" => Code::AmountOutOfRange,
        "-5" => Code::PaymentNotFound,
        "-6" | "-8" => Code::InvalidState,
        "-9" | "-98" => Code::NotPaid,
        "-16" => Code::NotAllowed,
        "-99" => Code::GatewayError,
        "unauthenticated" => Code::InvalidCredentials,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for PayStar {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(100_000)),
            max: Some(Money::rial(500_000_000)),
            ..Info::new(&self.name, "paystar", "پی‌استار", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.gateway_id, env, &name, "GATEWAY_ID");
        setting(&mut self.sign_key, env, &name, "SIGN_KEY");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let body = json!({
            "amount": order.amount,
            "order_id": order.id,
            "callback": order.callback_url,
            "callback_method": 1, // GET
            "sign": self.sign(order.amount, &[&order.id, &order.callback_url]),
        });
        let optional = [
            ("name", &*customer.name),
            ("phone", &customer.mobile),
            ("mail", &customer.email),
            ("description", &order.description),
        ];
        let data = self
            .send(client, "create", fields(body, &optional, &order.extra))
            .await?;
        payment.token = data.text(["ref_num"]);
        payment.redirect_url = format!("{BASE}payment?token={}", encode(&data.text(["token"])));

        Ok(())
    }

    /// Works for 10 minutes. It signs the card and the tracking code, which only the callback has,
    /// and keeps them in the payment's `meta` for the next time.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("ref_num"), &payment.token, "ref_num")?;
            let status = callback.get("status");
            if status != "1" {
                return Err(Error::new(code(status).unwrap_or(Code::NotPaid), status, ""));
            }
            payment.meta = ["card_number", "tracking_code"]
                .map(|field| (field.to_owned(), callback.get(field).to_owned()))
                .into();
        } else if self.verified(client, payment).await? {
            return Ok(());
        }

        let (card, tracking) = (payment.meta("card_number"), payment.meta("tracking_code"));
        let body = json!({
            "ref_num": payment.token,
            "amount": payment.amount,
            "sign": self.sign(payment.amount, &[&payment.token, card, tracking]),
        });
        let (card, tracking) = (card.to_owned(), tracking.to_owned());
        if let Err(error) = self.send(client, "verify", body).await {
            // After -6 an earlier verify arrived.
            if error.bank_code == "-6" && self.verified(client, payment).await? {
                return Ok(());
            }
            return Err(error);
        }
        payment.status = Status::Paid;
        payment.tracking_code = tracking;
        payment.card = card;

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let status = self.inquire(client, payment).await?.text(["status"]);
        payment.status = match status.as_str() {
            "SUCCEED" => Status::Paid,
            "INIT" | "VERIFY_PENDING" => Status::Pending,
            "FAILED" | "UNVERIFIED" => Status::Failed,
            "CANCELED" => Status::Canceled,
            "REVERSED" => Status::Reversed,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }
}

const BASE: &str = "https://core.paystar.ir/api/pardakht/";

impl PayStar {
    fn sign(&self, amount: Money, parts: &[&str]) -> String {
        let mut hash = Hmac::<Sha512>::new_from_slice(self.sign_key.as_bytes()).expect("HMAC takes a key of any size");
        hash.update(format!("{}#{}", amount.rials(), parts.join("#")).as_bytes());

        hex(&hash.finalize().into_bytes())
    }

    /// Whether an earlier verify arrived. `false` is a payment that can be verified now.
    async fn verified(&self, client: &Client, payment: &mut Payment) -> Result<bool> {
        let data = self.inquire(client, payment).await?;
        let status = data.text(["status"]);
        let reason = match status.as_str() {
            "SUCCEED" => {
                payment.took(Money::rial(data.int(["payment_amount"])))?;
                payment.status = Status::Paid;
                payment.already_verified = true;
                payment.tracking_code = data.text(["tracking_code"]);
                payment.card = data.text(["card_number"]);
                return Ok(true);
            }
            "VERIFY_PENDING" if payment.meta("tracking_code").is_empty() => {
                let message = "PayStar can't verify a payment without its callback";
                return Err(Error::new(Code::InProgress, status, message));
            }
            "VERIFY_PENDING" => return Ok(false),
            "INIT" => Code::InProgress,
            "CANCELED" => Code::Canceled,
            "UNVERIFIED" => Code::VerifyExpired,
            "FAILED" => Code::NotPaid,
            "REVERSED" => Code::InvalidState,
            _ => Code::UnknownError,
        };

        Err(Error::new(reason, status, ""))
    }

    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<Body> {
        self.send(client, "inquiry", json!({ "ref_num": payment.token })).await
    }

    /// Returns what is under `data`.
    async fn send(&self, client: &Client, method: &str, body: Value) -> Result<Body> {
        let request = Request::post(format!("{BASE}{method}"))
            .token(&self.gateway_id)
            .json(body);
        let res = client.send(request).await?;
        let status = res.text(["status"]);
        if status == "1" {
            return Ok(res.at(["data"]));
        }

        Err(res.failure(code(&status), status, res.text(["message"])))
    }
}
