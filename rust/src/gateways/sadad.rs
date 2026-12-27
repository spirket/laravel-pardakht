use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockModeEncrypt, KeyInit};
use async_trait::async_trait;
use base64::prelude::{BASE64_STANDARD, Engine};
use des::TdesEde3;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{encode, fields, number, same, tehran};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

/// Sadad, of Bank Melli.
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Sadad {
    /// The gateway's name, which its variables start with. Empty is `sadad`.
    pub name: String,
    /// `SADAD_MERCHANT_ID`.
    pub merchant_id: String,
    /// `SADAD_TERMINAL_ID`.
    pub terminal_id: String,
    /// `SADAD_KEY`, in base64 as Sadad gives it.
    pub key: String,
}

const HOST: &str = "https://sadad.shaparak.ir";

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "1103" => Code::PaymentNotFound,
        "3" | "1020" | "1033" => Code::MerchantInactive,
        "23" | "1004" | "1027" | "1028" | "1037" => Code::InvalidMerchant,
        "58" => Code::NotAllowed,
        "61" | "1017" | "1101" => Code::AmountOutOfRange,
        "101" => Code::VerifyExpired,
        "1000" | "1001" | "1018" | "1024" | "1026" | "1036" | "1055" | "1072" | "1104" => Code::InvalidRequest,
        "1002" | "1005" | "1006" | "1015" | "1056" | "1058" | "1064" | "1065" | "1066" | "1068" => Code::GatewayError,
        "1003" | "1029" => Code::InvalidIp,
        "1011" => Code::DuplicateOrder,
        "1012" | "1025" | "1053" => Code::InvalidCredentials,
        "1023" | "1030" => Code::InvalidCallbackUrl,
        "1105" => Code::NotPaid,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Sadad {
    fn info(&self) -> Info {
        Info::new(&self.name, "sadad", "سداد ملی", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant_id, env, &name, "MERCHANT_ID");
        setting(&mut self.terminal_id, env, &name, "TERMINAL_ID");
        setting(&mut self.key, env, &name, "KEY");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let id = number(&order.id);
        let body = json!({
            "MerchantId": self.merchant_id,
            "TerminalId": self.terminal_id,
            "Amount": order.amount,
            "OrderId": id,
            "LocalDateTime": tehran("%m/%d/%Y %-I:%M:%S %P"),
            "ReturnUrl": order.callback_url,
            "AdditionalData": order.description,
        });
        let body = fields(body, &[("UserId", &order.customer.mobile)], &order.extra);
        let signed = format!("{};{id};{}", self.terminal_id, order.amount.rials());
        let res = self
            .send(client, "/api/v0/Request/PaymentRequest", body, &signed)
            .await?;
        payment.token = res.text(["Token"]);
        payment.redirect_url = format!("{HOST}/Purchase?Token={}", encode(&payment.token));

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            let token = [callback.get("token"), callback.get("Token")].concat();
            same(&token, &payment.token, "token")?;
            if callback.get("ResCode") != "0" {
                return Err(Error::new(
                    Code::NotPaid,
                    callback.get("ResCode"),
                    callback.get("Description"),
                ));
            }
        }
        let body = json!({ "Token": payment.token });
        let res = self
            .send(client, "/VPG/api/v0/Advice/Verify", body, &payment.token)
            .await?;
        // Some of its answers have no amount.
        if res.int(["Amount"]) > 0 {
            payment.took(Money::rial(res.int(["Amount"])))?;
        }
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["SystemTraceNo"]);
        payment.reference = res.text(["RetrivalRefNo"]);
        payment.card = callback.map_or("", |callback| callback.get("PrimaryAccNo")).to_owned();

        Ok(())
    }
}

impl Sadad {
    async fn send(&self, client: &Client, path: &str, mut body: Value, signed: &str) -> Result<Response> {
        let signature = sign(signed, &self.key)
            .ok_or_else(|| Error::new(Code::InvalidCredentials, "", "the key must be 24 bytes in base64"))?;
        body["SignData"] = json!(signature);
        let res = client.send(Request::post(format!("{HOST}{path}")).json(body)).await?;
        let bank_code = res.text(["ResCode"]);
        if bank_code != "0" {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["Description"])));
        }

        Ok(res)
    }
}

/// Encrypts text with triple DES, which is what Sadad asks for.
fn sign(text: &str, key: &str) -> Option<String> {
    let cipher = ecb::Encryptor::<TdesEde3>::new_from_slice(&BASE64_STANDARD.decode(key).ok()?).ok()?;

    Some(BASE64_STANDARD.encode(cipher.encrypt_padded_vec::<Pkcs7>(text.as_bytes())))
}
