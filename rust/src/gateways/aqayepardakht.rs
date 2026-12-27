use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, or, same, together};
use crate::provider::{setting, variable};
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, PayerCheck, Payment, Payout, Request, Response,
    Result, Status,
};

/// [Aqaye Pardakht](https://aqayepardakht.ir/api/). The pin `sandbox` pays with no money.
#[derive(Clone, Default)]
pub struct AqayePardakht {
    /// The gateway's name, which its variables start with. Empty is `aqayepardakht`.
    pub name: String,
    /// `AQAYEPARDAKHT_PIN`.
    pub pin: String,
    /// `AQAYEPARDAKHT_ACCOUNT`, the account's number. The status of payments and payouts need it.
    pub account: String,
    /// `AQAYEPARDAKHT_CODE`, the account's secret.
    pub code: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-2" | "-3" | "-4" | "-7" | "-13" | "-17" => Code::InvalidRequest,
        "-5" => Code::AmountOutOfRange,
        "-6" => Code::InvalidMerchant,
        "-8" | "-9" => Code::PaymentNotFound,
        "-10" => Code::AmountMismatch,
        "-11" => Code::MerchantInactive,
        "-12" | "-14" => Code::NotAllowed,
        "-15" | "-16" => Code::InvalidCallbackUrl,
        "0" => Code::NotPaid,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for AqayePardakht {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::toman(1_000)),
            max: Some(Money::toman(400_000_000)),
            toman: true,
            payer_checks: vec![PayerCheck::Card],
            ..Info::new(&self.name, "aqayepardakht", "آقای پرداخت", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.pin, env, &name, "PIN");
        for (field, setting) in [(&mut self.account, "ACCOUNT"), (&mut self.code, "CODE")] {
            if field.is_empty() {
                *field = env.get(&variable(&name, setting)).unwrap_or_default();
            }
        }

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "amount": order.amount.tomans(),
            "callback": order.callback_url,
            "callback_method": "GET",
            "invoice_id": order.id,
        });
        let optional = [
            ("mobile", order.mobile()),
            ("email", &order.customer.email),
            ("description", &order.description),
        ];
        let mut body = fields(body, &optional, &order.extra);
        if let Some(card) = order.payer.card() {
            body["card_number"] = json!(card);
        }
        let res = self.send(client, "create", body).await?;
        payment.token = res.text(["transid"]);
        let sandbox = if self.pin == "sandbox" { "sandbox/" } else { "" };
        payment.redirect_url = format!("https://panel.aqayepardakht.ir/startpay/{sandbox}{}", payment.token);

        Ok(())
    }

    /// Its answer has no details, so the tracking code and the card are what the callback says.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("transid"), &payment.token, "transid")?;
            if callback.get("status") != "1" {
                return Err(Error::new(Code::NotPaid, callback.get("status"), ""));
            }
            callback.get("tracking_number").clone_into(&mut payment.tracking_code);
            callback.get("cardnumber").clone_into(&mut payment.card);
        }
        let body = json!({ "amount": payment.amount.tomans(), "transid": payment.token });
        match self.send(client, "verify", body).await {
            Ok(_) => {}
            // The customer may still be at the bank.
            Err(error) if callback.is_none() && error.code == Code::NotPaid => {
                return Err(Error::new(Code::InProgress, "0", ""));
            }
            Err(error) if error.bank_code == "2" => payment.already_verified = true,
            Err(error) => return Err(error),
        }
        payment.status = Status::Paid;
        if payment.tracking_code.is_empty() {
            payment.tracking_code.clone_from(&payment.token);
        }

        Ok(())
    }

    /// Aqaye Pardakht doesn't tell whether the payment was verified, so one that isn't paid here
    /// stays pending until verify.
    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let body = json!({ "transid": payment.token });
        let res = self.service(client, "transinquiry", status_code, body).await?;
        let bank_code = res.text(["code"]);
        if bank_code != "1" {
            return Err(res.failure(status_code(&bank_code), bank_code, ""));
        }
        if payment.status != Status::Paid {
            payment.status = Status::Pending;
        }

        Ok(())
    }

    /// Only to an IBAN that is registered in the panel. Aqaye Pardakht doesn't take the
    /// application's id.
    async fn send_payout(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        if payout.amount.rials() % 10 != 0 {
            let message = "Aqaye Pardakht takes only whole tomans";
            return Err(Error::new(Code::AmountOutOfRange, "", message));
        }
        let body = json!({ "amount": payout.amount.tomans(), "iban": payout.iban });
        let body = fields(body, &[], &payout.extra);
        let mut with_pin = body.clone();
        with_pin["pin"] = json!(self.pin);
        let res = match self.service(client, "withdraw/request", payout_code, with_pin).await {
            // Some accounts must not send the pin.
            Err(error) if error.bank_code == "-13" => {
                self.service(client, "withdraw/request", payout_code, body).await?
            }
            result => result?,
        };

        withdrawn(payout, &res)
    }

    /// When the answer of `send_payout` was lost there is nothing to ask with, and a person must
    /// look in the panel.
    async fn payout_status(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        if payout.tracking_code.is_empty() {
            let message = "look for the payout in Aqaye Pardakht's panel";
            return Err(Error::new(Code::UnknownResult, "", message));
        }
        let body = json!({ "id": payout.tracking_code });
        let res = self.service(client, "withdraw/details", payout_code, body).await?;

        withdrawn(payout, &res)
    }

    /// The money in the account.
    async fn balance(&self, client: &Client) -> Result<Money> {
        let res = self.service(client, "getmoney", balance_code, json!({})).await?;

        Ok(Money::toman(res.int(["money"])))
    }
}

// Each service of the account has its own meaning for a code.

fn status_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-2" | "-3" => Code::InvalidRequest,
        "-4" | "-7" => Code::InvalidCredentials,
        "-5" => Code::MerchantInactive,
        "-6" => Code::PaymentNotFound,
        "0" => Code::InProgress, // not paid, and the customer may still be at the bank
        _ => return None,
    })
}

fn balance_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-2" => Code::InvalidRequest,
        "-3" | "-5" => Code::InvalidCredentials,
        "-4" => Code::MerchantInactive,
        _ => return None,
    })
}

/// -8 is not here, because the documentation gives it two meanings.
fn payout_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-2" | "-5" | "-6" | "-7" | "-9" | "-10" | "-13" => Code::InvalidRequest,
        "-3" | "-4" => Code::InvalidCredentials,
        "-11" | "-12" => Code::InsufficientBalance,
        "-14" | "-15" => Code::InvalidMerchant,
        "-16" | "-17" => Code::NotAllowed,
        "-18" => Code::GatewayError,
        "-19" => Code::NotFound,
        "-20" => Code::MerchantInactive,
        "-21" => Code::AmountOutOfRange,
        _ => return None,
    })
}

fn withdrawn(payout: &mut Payout, res: &Response) -> Result<()> {
    let mut parts = Vec::new();
    for part in res.list(["data"]) {
        parts.push(match part.text(["status"]).as_str() {
            "0" => Status::Pending,
            "1" => Status::Paid,
            "2" => Status::Canceled,
            _ => Status::Unknown, // 3 is blocked, which doesn't tell where the money is
        });
        payout.tracking_code = or(part.text(["id"]), || payout.tracking_code.clone());
        payout.reference = or(part.text(["tracking_number"]), || payout.reference.clone());
    }
    payout.status = together(&parts)?;

    Ok(())
}

impl AqayePardakht {
    /// Sends a request of the account, which has a secret of its own.
    async fn service(
        &self,
        client: &Client,
        path: &str,
        known: fn(&str) -> Option<Code>,
        mut body: Value,
    ) -> Result<Response> {
        if self.account.is_empty() || self.code.is_empty() {
            let message = "this needs Aqaye Pardakht's account and code";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        body["account"] = json!(self.account);
        body["code"] = json!(self.code);
        let url = format!("https://panel.aqayepardakht.ir/api/v2/{path}");
        let res = client.send(Request::post(url).json(body)).await?;
        if res.text(["status"]) == "success" {
            return Ok(res);
        }
        let bank_code = res.text(["code"]);

        Err(res.failure(known(&bank_code), bank_code, res.text(["message"])))
    }

    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["pin"] = json!(self.pin);
        let url = format!("https://panel.aqayepardakht.ir/api/v2/{method}");
        let res = client.send(Request::post(url).json(body)).await?;
        let bank_code = res.text(["code"]);
        if res.text(["status"]) == "success" && (method != "verify" || bank_code == "1") {
            return Ok(res);
        }

        Err(res.failure(code(&bank_code), bank_code, res.text(["message"])))
    }
}
