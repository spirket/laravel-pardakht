use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, number, or, same, same_amount, tehran};
use crate::provider::{payer_checks, setting, variable};
use crate::{
    Access, Callback, Client, Code, Error, Gateway, Info, Kind, Order, PayerCheck, Payment, Request, Response, Result,
    Status,
};

/// [Pasargad Electronic Payment](https://github.com/pep-ipg/Dorsa-IPG-pasargad) (PEP).
#[derive(Clone, Default)]
pub struct Pasargad {
    /// The gateway's name, which its variables start with. Empty is `pasargad`.
    pub name: String,
    /// `PASARGAD_USERNAME`.
    pub username: String,
    /// `PASARGAD_PASSWORD`.
    pub password: String,
    /// `PASARGAD_TERMINAL_NUMBER`.
    pub terminal_number: String,
    /// `PASARGAD_URL`, for another server.
    pub url: String,
    /// What the contract has to check of an order's payer, `PASARGAD_PAYER_CHECKS`:
    /// `national_code,mobile`.
    pub payer_checks: Vec<PayerCheck>,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1" | "13022" | "13025" | "13030" | "13033" | "13082" => Code::NotPaid,
        // The mobile, or the national code, is not of the card's owner.
        "13027" | "13323" => Code::PayerMismatch,
        "2" => Code::UnknownResult,
        "401" | "13001" | "13002" | "13004" | "13008" | "13303" | "13352" | "13407" => Code::InvalidCredentials,
        "500" | "13005" | "13084" | "13085" | "13091" | "13096" | "13319" | "13329" => Code::GatewayError,
        "13000" | "13350" | "13351" => Code::InvalidRequest,
        "13003" | "13062" | "13094" => Code::DuplicateOrder,
        "13009" | "13016" | "13018" => Code::PaymentNotFound,
        "13021" | "13045" => Code::Canceled,
        "13028" => Code::InvalidCallbackUrl,
        "13029" | "13035" | "13076" => Code::InvalidState,
        "13047" | "13099" | "13301" | "13343" | "13399" => Code::InvalidMerchant,
        "13049" => Code::InProgress,
        "13055" | "13068" => Code::AmountOutOfRange,
        "13075" => Code::VerifyExpired,
        "13300" => Code::MerchantInactive,
        "13354" | "13371" => Code::NotAllowed,
        _ => return None,
    })
}

// Of a payment that an earlier call confirmed.
const DONE: &[&str] = &["13029", "13046"];

#[async_trait]
impl Gateway for Pasargad {
    fn info(&self) -> Info {
        let mut checks = vec![PayerCheck::Card];
        checks.extend(&self.payer_checks);

        Info {
            payer_checks: checks,
            hashes_cards: true,
            ..Info::new(&self.name, "pasargad", "پاسارگاد", Kind::Bank)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");
        setting(&mut self.terminal_number, env, &name, "TERMINAL_NUMBER");
        if self.url.is_empty() {
            self.url = env
                .get(&variable(&name, "URL"))
                .unwrap_or_else(|| "https://pep.shaparak.ir/dorsa1".to_owned());
        }

        payer_checks(
            &mut self.payer_checks,
            env,
            &name,
            &[PayerCheck::NationalCode, PayerCheck::Mobile],
        )
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "invoice": number(&order.id).to_string(),
            "invoiceDate": tehran("%Y/%m/%d %H:%M:%S"),
            "amount": order.amount,
            "serviceCode": 8,
            "serviceType": "PURCHASE",
            "terminalNumber": self.terminal_number,
            "callbackApi": order.callback_url,
        });
        let mut body = fields(body, &[], &order.extra);
        for check in self.info().enforces(&order.payer) {
            match check {
                PayerCheck::NationalCode => body["nationalCode"] = json!(order.payer.national_code),
                PayerCheck::Mobile => body["mobileNumber"] = json!(order.payer.mobile),
                // Pasargad doesn't explain how to write more than one.
                _ => body["pans"] = json!(order.payer.card()),
            }
        }
        let res = self.send(client, "purchase", body, &[]).await?;
        payment.token = res.text(["data", "urlId"]);
        payment.redirect_url = res.text(["data", "url"]);

        Ok(())
    }

    /// Asks what the customer paid, and then for the money.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        let id = number(&payment.id).to_string();
        if let Some(callback) = callback {
            same(callback.get("invoiceId"), &id, "invoiceId")?;
            let status = callback.get("status");
            match status.to_lowercase().as_str() {
                "cancel" => return Err(Error::new(Code::Canceled, status, "")),
                "failed" | "expire" => return Err(Error::new(Code::NotPaid, status, "")),
                _ => {}
            }
        }
        let res = self
            .send(client, "payment-inquiry", json!({ "invoiceId": id }), &[])
            .await?;
        let status = res.text(["data", "status"]);
        payment.already_verified = DONE.contains(&status.as_str());
        if status == "13022" && callback.is_none() {
            return Err(Error::new(Code::InProgress, status, ""));
        }
        if !payment.already_verified && !["0", "13031", "13034"].contains(&status.as_str()) {
            return Err(res.failure(code(&status), status, ""));
        }
        same_amount(res.int(["data", "amount"]), payment, payment.already_verified)?;
        payment.tracking_code = res.text(["data", "referenceNumber"]);
        payment.card = res.text(["data", "cardNumber"]);
        payment.card_hash = res.text(["data", "hashedCardNumber"]);
        if !payment.already_verified {
            let res = self.send(client, "confirm-transactions", named(payment), DONE).await?;
            payment.already_verified = res.text(["resultCode"]) != "0";
            let card = res.text(["data", "maskedCardNumber"]);
            if !card.is_empty() {
                payment.card = card;
            }
            payment.card_hash = or(res.text(["data", "hashedCardNumber"]), || payment.card_hash.clone());
        }
        payment.status = Status::Paid;

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let body = json!({ "invoiceId": number(&payment.id).to_string() });
        let res = self.send(client, "payment-inquiry", body, &[]).await?;
        let status = res.text(["data", "status"]);
        payment.status = match status.as_str() {
            "13029" | "13046" => Status::Paid,
            "13034" => Status::Verified,
            "0" | "13022" | "13031" => Status::Pending,
            "13021" | "13045" => Status::Canceled,
            "13025" | "13030" => Status::Failed,
            "13033" => Status::Reversed,
            _ => return Err(res.failure(code(&status), status, "")),
        };

        Ok(())
    }

    /// Works for a paid payment that verify, which confirms, was not called for. Pasargad reverses
    /// only what its own softer verify had, so that goes first.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let done = &["13033"];
        let res = self.send(client, "verify-transactions", named(payment), done).await?;
        if res.text(["resultCode"]) == "0" {
            self.send(client, "reverse-transactions", named(payment), done).await?;
        }
        payment.status = Status::Reversed;

        Ok(())
    }
}

fn named(payment: &Payment) -> Value {
    json!({ "invoice": number(&payment.id).to_string(), "urlId": payment.token })
}

impl Pasargad {
    /// `done` has the codes of what an earlier call did.
    async fn send(&self, client: &Client, path: &str, body: Value, done: &[&str]) -> Result<Response> {
        let access = Access {
            account: &[&self.url, &self.username],
            login: || self.login(client),
        };
        let request = Request::post(format!("{}/api/payment/{path}", self.url)).json(body);
        let res = access.send(client, request).await?;
        let bank_code = res.text(["resultCode"]);
        if bank_code != "0" && !done.contains(&bank_code.as_str()) {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["resultMsg"])));
        }

        Ok(res)
    }

    /// Pasargad doesn't tell how long a token lives, and a 401 brings a new one.
    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let body = json!({ "username": self.username, "password": self.password });
        let request = Request::post(format!("{}/token/getToken", self.url)).json(body);
        let res = client.send(request).await?;
        let token = res.text(["token"]);
        if token.is_empty() {
            let bank_code = res.text(["resultCode"]);
            return Err(res.failure(code(&bank_code), bank_code, res.text(["resultMsg"])));
        }

        Ok((token, 300))
    }
}
