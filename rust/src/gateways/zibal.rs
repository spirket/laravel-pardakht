use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Map, Value, json};

use super::{fields, joined, or, same, together};
use crate::provider::{setting, variable};
use crate::{
    Body, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, PayerCheck, Payment, Refund, Request,
    Response, Result, Status,
};

/// [Zibal](https://help.zibal.ir/ipg), with the refunds of [its platform](https://help.zibal.ir/platform/).
/// The merchant `zibal` pays with no money.
#[derive(Clone, Default)]
pub struct Zibal {
    /// The gateway's name, which its variables start with. Empty is `zibal`.
    pub name: String,
    /// `ZIBAL_MERCHANT`.
    pub merchant: String,
    /// `ZIBAL_ACCESS_TOKEN`, one of the panel's API tokens. Refunds need it.
    pub access_token: String,
    /// `ZIBAL_ACCOUNT_ID`, the company's bank account that is connected to Zibal and that refunds leave.
    pub account_id: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "102" | "104" => Code::InvalidMerchant,
        "103" => Code::MerchantInactive,
        "105" | "113" => Code::AmountOutOfRange,
        "106" => Code::InvalidCallbackUrl,
        "107" | "108" | "109" | "110" | "111" | "114" | "116" | "117" | "118" | "140" | "141" => Code::InvalidRequest,
        "112" => Code::NotAllowed,
        "115" => Code::InvalidIp,
        "202" => Code::NotPaid,
        "203" => Code::PaymentNotFound,
        _ => return None,
    })
}

fn account_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "2" | "3" | "8" => Code::InvalidCredentials,
        "4" => Code::NotAllowed,
        "6" => Code::InvalidRequest,
        "7" => Code::InvalidIp,
        _ => return None,
    })
}

fn refund_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "1" => Code::PaymentNotFound,
        "2" | "14" => Code::InvalidCredentials,
        "3" | "4" => Code::DuplicateOrder,
        "5" | "7" | "8" | "15" | "16" => Code::RefundNotAllowed,
        "6" => Code::RefundExceedsPayment,
        "9" | "11" | "29" => Code::InsufficientBalance,
        "10" | "17" => Code::AmountOutOfRange,
        "18" | "20" => Code::RefundFailed,
        "19" | "500" => Code::UnknownResult,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Zibal {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(1_000)),
            max: Some(Money::rial(4_000_000_000)),
            payer_checks: vec![PayerCheck::NationalCode, PayerCheck::Mobile, PayerCheck::Cards],
            ..Info::new(&self.name, "zibal", "زیبال", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant, env, &name, "MERCHANT");
        for (field, setting) in [
            (&mut self.access_token, "ACCESS_TOKEN"),
            (&mut self.account_id, "ACCOUNT_ID"),
        ] {
            if field.is_empty() {
                *field = env.get(&variable(&name, setting)).unwrap_or_default();
            }
        }

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({ "amount": order.amount, "callbackUrl": order.callback_url, "orderId": order.id });
        let optional = [("description", &*order.description), ("mobile", order.mobile())];
        let mut body = fields(body, &optional, &order.extra);
        let payer = &order.payer;
        if !payer.national_code.is_empty() {
            body["nationalCode"] = json!(payer.national_code);
        }
        if !payer.mobile.is_empty() {
            body["mobile"] = json!(payer.mobile);
            body["checkMobileWithCard"] = json!(true);
        }
        if !payer.cards.is_empty() {
            body["allowedCards"] = json!(payer.cards);
        }
        let res = self.send(client, "request", body).await?;
        payment.token = res.text(["trackId"]);
        payment.redirect_url = format!("https://gateway.zibal.ir/start/{}", payment.token);

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("trackId"), &payment.token, "trackId")?;
            if callback.get("success") != "1" {
                let status = callback.get("status");
                let reason = wrong(status).unwrap_or(Code::NotPaid);
                return Err(Error::new(reason, status, ""));
            }
        } else {
            // Verify calls a payment not paid whose customer is still at the bank, so without a
            // callback the status comes first.
            let status = self.inquire(client, payment).await?.text(["status"]);
            if let Some(reason) = wrong(&status) {
                return Err(Error::new(reason, status, ""));
            }
        }

        let mut res = self.send(client, "verify", track_id(payment)).await?;
        payment.already_verified = res.text(["result"]) == "201";
        if payment.already_verified {
            // The answer to a second verify has no details.
            res = self.inquire(client, payment).await?;
            let status = res.text(["status"]);
            if status != "1" {
                return Err(Error::new(Code::InvalidState, status, ""));
            }
        }
        payment.took(Money::rial(res.int(["amount"])))?;
        payment.status = Status::Paid;
        payment.tracking_code = or(res.text(["refNumber"]), || payment.token.clone());
        payment.card = res.text(["cardNumber"]);

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let status = self.inquire(client, payment).await?.text(["status"]);
        payment.status = match (status.as_str(), wrong(&status)) {
            ("1", _) => Status::Paid,
            ("2" | "-1", _) => Status::Pending,
            ("15", _) => Status::Refunded,
            ("16", _) => Status::RefundPending,
            ("18", _) => Status::Reversed,
            (_, Some(Code::Canceled)) => Status::Canceled,
            (_, Some(Code::NotPaid)) => Status::Failed,
            (_, reason) => return Err(Error::new(reason.unwrap_or(Code::UnknownError), status, "")),
        };

        Ok(())
    }

    /// From the company's bank account that is connected to Zibal. A whole payment is reversed when its
    /// bank still can, and that is at once.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let mut body = track_id(payment);
        body["accountId"] = json!(self.account_id);
        body["amount"] = json!(refund.amount);
        body["tryReverse"] = json!(refund.amount == payment.amount);
        let body = fields(body, &[("description", &refund.reason)], &Map::new());
        let res = self.account(client, "refund", body, refund_code).await?;
        refund.status = if res.is_true(["data", "reversed"]) {
            Status::Refunded
        } else {
            Status::RefundPending
        };
        refund.tracking_code = ids(&res.list(["data", "split"]));

        Ok(())
    }

    /// Without a `tracking_code`, because its answer was lost, it takes the refunds of the payment when
    /// they are of this amount.
    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let lost = refund.tracking_code.is_empty();
        let asked = if lost {
            vec![json!({ "transactionTrackId": track_id(payment)["trackId"] })]
        } else {
            let ids = refund.tracking_code.split(',');
            ids.map(|id| json!({ "refundId": id })).collect()
        };
        let mut parts = Vec::new();
        for which in asked {
            let res = self.account(client, "refund/inquiry", which, account_code).await?;
            if res.is_true(["reversed"]) || res.is_true(["data", "reversed"]) {
                refund.status = Status::Refunded;
                return Ok(());
            }
            if !res.is_list(["data"]) {
                return Err(Error::new(Code::UnknownError, "", "the answer has no refunds"));
            }
            parts.extend(res.list(["data"]));
        }
        if parts.is_empty() {
            return Err(Error::new(Code::RefundNotFound, "", ""));
        }
        if lost && parts.iter().map(|part| part.int(["amount"])).sum::<i64>() != refund.amount.rials() {
            let message = "the payment has refunds of another amount";
            return Err(Error::new(Code::UnknownResult, "", message));
        }
        let statuses = parts.iter().map(|part| match part.text(["status"]).as_str() {
            "0" | "1" => Status::Pending,
            "2" => Status::Paid,
            "3" => Status::Failed,
            _ => Status::Unknown,
        });
        refund.status = match together(&statuses.collect::<Vec<_>>())? {
            Status::Paid => Status::Refunded,
            Status::Pending => Status::RefundPending,
            other => other,
        };
        refund.tracking_code = ids(&parts);

        Ok(())
    }
}

/// Why a payment of this status can't be verified, or `None` when it can.
fn wrong(status: &str) -> Option<Code> {
    Some(match status.parse().unwrap_or(0) {
        1 | 2 => return None,
        -1 => Code::InProgress,
        -2 | 11 => Code::GatewayError,
        3 => Code::Canceled,
        15 | 16 | 18 => Code::InvalidState,
        4..=21 => Code::NotPaid,
        _ => Code::UnknownError,
    })
}

fn ids(parts: &[Body]) -> String {
    joined(parts.iter().map(|part| part.text(["refundId"])))
}

fn track_id(payment: &Payment) -> Value {
    json!({ "trackId": payment.token.parse::<i64>().unwrap_or(0) })
}

impl Zibal {
    async fn account(
        &self,
        client: &Client,
        path: &str,
        body: Value,
        code: fn(&str) -> Option<Code>,
    ) -> Result<Response> {
        if self.access_token.is_empty() || self.account_id.is_empty() {
            let message = "this needs Zibal's access_token and account_id";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        let request = Request::post(format!("https://api.zibal.ir/v1/account/{path}"));
        let res = client.send(request.token(&self.access_token).json(body)).await?;
        let result = res.text(["result"]);
        // 1 is a success, and in an error it is a payment that Zibal doesn't know.
        if res.ok() && result == "1" {
            return Ok(res);
        }

        Err(res.failure(code(&result), result, res.text(["message"])))
    }

    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<Response> {
        self.send(client, "inquiry", track_id(payment)).await
    }

    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["merchant"] = json!(self.merchant);
        let res = client
            .send(Request::post(format!("https://gateway.zibal.ir/v1/{method}")).json(body))
            .await?;
        let result = res.text(["result"]);
        if result == "100" || (method == "verify" && result == "201") {
            return Ok(res);
        }

        Err(res.failure(code(&result), result, res.text(["message"])))
    }
}
