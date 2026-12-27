use super::unhex;
use crate::client::hex;
use aes::Aes256;
use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockModeEncrypt, KeyIvInit};
use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, same};
use crate::provider::{setting, variable};
use crate::{Body, Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Request, Result, Status};

/// Azki Vam, which is paid in installments.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Azki {
    /// The gateway's name, which its variables start with. Empty is `azki`.
    pub name: String,
    /// `AZKI_MERCHANT_ID`.
    pub merchant_id: String,
    /// `AZKI_KEY`, 64 hex digits.
    pub key: String,
    /// `AZKI_URL`, for another server.
    pub url: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1" => Code::GatewayError,
        "2" | "5" => Code::PaymentNotFound,
        "4" | "32" | "44" | "51" => Code::InvalidRequest,
        "15" => Code::NotAllowed,
        "16" | "19" | "28" | "59" | "60" => Code::InvalidState,
        "17" => Code::VerifyExpired,
        "18" => Code::InvalidCredentials,
        "20" | "21" => Code::CustomerNotEligible,
        "33" | "34" => Code::MerchantInactive,
        _ => return None,
    })
}

/// The numbers of a ticket. 8 is paid and waits for verify.
fn status(bank_status: &str) -> Option<Status> {
    Some(match bank_status {
        "1" | "8" => Status::Pending,
        "2" | "6" | "9" => Status::Paid,
        "3" => Status::Reversed,
        "4" | "7" => Status::Failed,
        "5" => Status::Canceled,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Azki {
    fn info(&self) -> Info {
        Info::new(&self.name, "azki", "ازکی‌وام", Kind::PayLater)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant_id, env, &name, "MERCHANT_ID");
        setting(&mut self.key, env, &name, "KEY");
        if self.url.is_empty() {
            self.url = env
                .get(&variable(&name, "URL"))
                .unwrap_or_else(|| "https://api.azkivam.com".to_owned());
        }

        Ok(())
    }

    /// The items and the customer's mobile are required.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let items: Vec<_> = order
            .items
            .iter()
            .map(|item| json!({ "name": item.name, "count": item.count, "amount": item.price, "url": "" }))
            .collect();
        let body = json!({
            "amount": order.amount,
            "redirect_uri": order.callback_url,
            "fallback_uri": order.callback_url,
            "provider_id": order.id,
            "mobile_number": order.customer.mobile,
            "merchant_id": self.merchant_id,
            "description": order.description,
            "items": items,
        });
        let res = self
            .send(client, "/payment/purchase", fields(body, &[], &order.extra))
            .await?;
        payment.token = res.text(["ticket_id"]);
        payment.redirect_url = res.text(["payment_uri"]);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        let ticket = callback.map_or("", |callback| callback.get("ticket_id"));
        if !ticket.is_empty() {
            same(ticket, &payment.token, "ticket_id")?;
        }
        let bank_status = self.inquire(client, payment).await?;
        match status(&bank_status) {
            Some(Status::Paid) => payment.already_verified = true,
            Some(Status::Pending) if bank_status == "8" => {
                self.send(client, "/payment/verify", json!({ "ticket_id": payment.token }))
                    .await?;
            }
            Some(Status::Pending) => return Err(Error::new(Code::InProgress, bank_status, "")),
            Some(Status::Canceled) => return Err(Error::new(Code::Canceled, bank_status, "")),
            Some(_) => return Err(Error::new(Code::NotPaid, bank_status, "")),
            None => return Err(Error::new(Code::UnknownError, bank_status, "")),
        }
        payment.status = Status::Paid;
        payment.tracking_code.clone_from(&payment.token);

        Ok(())
    }

    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let body = json!({ "ticket_id": payment.token, "provider_id": payment.id });
        match self.send(client, "/payment/reverse", body).await {
            // 16 is a reverse whose first answer was lost.
            Err(error) if error.bank_code != "16" => return Err(error),
            _ => payment.status = Status::Reversed,
        }

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let bank_status = self.inquire(client, payment).await?;
        payment.status = status(&bank_status).ok_or_else(|| Error::new(Code::UnknownError, bank_status, ""))?;

        Ok(())
    }
}

impl Azki {
    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<String> {
        let body = json!({ "ticket_id": payment.token });

        Ok(self.send(client, "/payment/status", body).await?.text(["status"]))
    }

    /// Returns what is under `result`.
    async fn send(&self, client: &Client, path: &str, body: Value) -> Result<Body> {
        let signature = sign(path, &self.key, laravel::now().timestamp().as_second())
            .ok_or_else(|| Error::new(Code::InvalidCredentials, "", "the key must be 64 hex digits"))?;
        let request = Request::post(format!("{}{path}", self.url))
            .json(body)
            .header("MerchantId", &self.merchant_id)
            .header("Signature", signature);
        let res = client.send(request).await?;
        let bank_code = res.text(["rsCode"]);
        if bank_code != "0" {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["message"])));
        }

        Ok(res.at(["result"]))
    }
}

/// Encrypts the path, the time, and the method with the key.
fn sign(path: &str, key: &str, now: i64) -> Option<String> {
    let cipher = cbc::Encryptor::<Aes256>::new_from_slices(&unhex(key)?, &[0; 16]).ok()?;

    Some(hex(&cipher.encrypt_padded_vec::<Pkcs7>(
        format!("{path}#{now}#POST#{key}").as_bytes(),
    )))
}

#[test]
fn signs() {
    let key = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
    let signature = sign("/payment/purchase", key, 1_700_000_000).unwrap();
    assert!(signature.starts_with("c299081e7624b31e7c4dcb528e4e1881"), "{signature}");
    assert_eq!(sign("/payment/purchase", "wrong", 0), None);
}
