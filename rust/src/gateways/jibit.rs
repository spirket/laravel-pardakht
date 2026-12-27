use async_trait::async_trait;
use laravel::config::Env;
use serde_json::json;

use super::{encode, fields, or, same, same_amount};
use crate::provider::setting;
use crate::{
    Access, Body, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Refund, Request, Response,
    Result, Status,
};

/// [Jibit's payment gateway](https://napi.jibit.ir/ppg/v3/static/docs) (PPG). It takes an order's id only once.
#[derive(Clone, Default)]
pub struct Jibit {
    /// The gateway's name, which its variables start with. Empty is `jibit`.
    pub name: String,
    /// `JIBIT_API_KEY`.
    pub api_key: String,
    /// `JIBIT_SECRET_KEY`.
    pub secret_key: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "ip.not_trusted" | "untrusted_client_ip.no_whitelist" => Code::InvalidIp,
        "security.bad_credentials" | "security.auth_required" | "token.verification_failed" => Code::InvalidCredentials,
        "client.not_active" => Code::MerchantInactive,
        "amount.not_enough" | "amount_plus_wage.permitted_value_exceeded" => Code::AmountOutOfRange,
        "daily_limitation.reached" => Code::NotAllowed,
        "callbackUrl.is_required" | "callbackUrl.is_invalid" => Code::InvalidCallbackUrl,
        "clientReferenceNumber.duplicated" => Code::DuplicateOrder,
        "too_many_requests" => Code::TooManyRequests,
        "web.invalid_or_missing_body" => Code::InvalidRequest,
        "purchase.not_found" => Code::PaymentNotFound,
        "purchase.invalid_state" | "purchase.already_reversed" | "purchase.refunded" => Code::InvalidState,
        "purchase.not_reversible" | "reverse.is_not_enabled" | "reverse.not_supported" | "refund.not_supported" => {
            Code::RefundNotAllowed
        }
        "balances.not_enough" => Code::RefundFailed,
        "transfer.not_found" => Code::RefundNotFound,
        "server.error" => Code::GatewayError,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Jibit {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(5_000)),
            max: Some(Money::rial(2_000_000_000)),
            ..Info::new(&self.name, "jibit", "جیبیت", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.api_key, env, &name, "API_KEY");
        setting(&mut self.secret_key, env, &name, "SECRET_KEY");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "amount": order.amount,
            "currency": "IRR",
            "callbackUrl": order.callback_url,
            "clientReferenceNumber": order.id,
        });
        let optional = [
            ("payerMobileNumber", &*order.customer.mobile),
            ("description", &order.description),
        ];
        let body = fields(body, &optional, &order.extra);
        let res = self
            .send(client, Request::post(format!("{BASE}purchases")).json(body))
            .await?;
        payment.token = or(res.text(["purchaseIdStr"]), || res.text(["purchaseId"]));
        payment.redirect_url = res.text(["pspSwitchingUrl"]);

        Ok(())
    }

    /// Jibit's answer has only a status, so the purchase comes first with the amount and the bank's
    /// number.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("purchaseId"), &payment.token, "purchaseId")?;
            if callback.get("status") == "FAILED" {
                let reason = callback.get("failReason");
                let canceled = reason == "CANCELLED_BY_USER";
                return Err(Error::new(
                    if canceled { Code::Canceled } else { Code::NotPaid },
                    reason,
                    "",
                ));
            }
        }
        let sent = |field| {
            callback
                .map(|callback| callback.get(field).to_owned())
                .unwrap_or_default()
        };
        let purchase = self.purchase(client, payment).await?;
        same_amount(purchase.int(["amount"]), payment)?;
        payment.tracking_code = or(purchase.text(["pspRrn"]), || {
            or(purchase.text(["pspRRN"]), || sent("pspRRN"))
        });
        payment.card = or(purchase.text(["pspMaskedCardNumber"]), || sent("payerMaskedCardNumber"));

        let state = purchase.text(["state"]);
        let reason = match state.as_str() {
            "SUCCESS" | "MANUALLY_SUCCESS" => {
                payment.status = Status::Paid;
                payment.already_verified = true;
                return Ok(());
            }
            "IN_PROGRESS" => Some(Code::InProgress),
            "FAILED" => Some(Code::NotPaid),
            "EXPIRED" => Some(Code::VerifyExpired),
            "REVERSED" => Some(Code::InvalidState),
            _ => None,
        };
        if let Some(reason) = reason {
            return Err(Error::new(reason, state, ""));
        }

        let url = format!("{BASE}purchases/{}/verify", encode(&payment.token));
        let status = self.send(client, Request::post(url)).await?.text(["status"]);
        payment.already_verified = match status.as_str() {
            "SUCCESSFUL" => false,
            "ALREADY_VERIFIED" => true,
            "FAILED" => return Err(Error::new(Code::NotPaid, status, "")),
            "NOT_VERIFIABLE" => return Err(Error::new(Code::InvalidState, status, "")),
            _ => return Err(Error::new(Code::UnknownResult, status, "")),
        };
        payment.status = Status::Paid;

        Ok(())
    }

    /// Only for the accounts that can.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let body = json!({ "purchaseId": payment.token, "clientReferenceNumber": payment.id });
        let res = self
            .send(client, Request::post(format!("{BASE}purchases/reverse")).json(body))
            .await?;
        let status = res.text(["status"]);
        let reason = match status.as_str() {
            "SUCCESSFUL" | "ALREADY_REVERSED" => {
                payment.status = Status::Reversed;
                return Ok(());
            }
            "NOT_REVERSIBLE" => Code::RefundNotAllowed,
            "FAILED" => Code::RefundFailed,
            _ => Code::UnknownResult,
        };

        Err(Error::new(reason, status, ""))
    }

    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let body = json!({
            "purchaseId": payment.token,
            "clientReferenceNumber": payment.id,
            "amount": refund.amount,
        });
        let res = self
            .send(client, Request::post(format!("{BASE}purchases/refund")).json(body))
            .await?;
        refund.status = Status::RefundPending;
        refund.tracking_code = res.text(["transferId"]);

        Ok(())
    }

    /// Jibit doesn't take the refund's own id, so when the answer to a part of a payment was lost
    /// and there is another refund of the same amount, a person must look in Jibit's panel.
    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let url = format!("{BASE}purchases/refunds/{}", encode(&payment.token));
        let res = self.send(client, Request::get(url)).await?;
        let found = res.list(["transfers"]).into_iter().find_map(|transfer| {
            let id = or(transfer.text(["transferID"]), || transfer.text(["transferId"]));
            let same = if refund.tracking_code.is_empty() {
                transfer.int(["amount"]) == refund.amount.rials()
            } else {
                id == refund.tracking_code
            };

            same.then(|| (id, transfer.text(["state"])))
        });
        let Some((id, state)) = found else {
            return Err(Error::new(Code::RefundNotFound, "", ""));
        };
        if refund.tracking_code.is_empty() && refund.amount != payment.amount {
            let message = format!("there is a refund of this amount, and it may be another one: {id}");
            return Err(Error::new(Code::UnknownResult, "", message));
        }
        refund.tracking_code = id;
        refund.status = match state.as_str() {
            "TRANSFERRED" => Status::Refunded,
            "FAILED" | "MANUALLY_FAILED" | "CANCELLED" => Status::Failed,
            _ => Status::RefundPending,
        };

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let state = self.purchase(client, payment).await?.text(["state"]);
        payment.status = match state.as_str() {
            "SUCCESS" | "MANUALLY_SUCCESS" => Status::Paid,
            "IN_PROGRESS" | "READY_TO_VERIFY" => Status::Pending,
            "FAILED" | "EXPIRED" => Status::Failed,
            "REVERSED" => Status::Reversed,
            "UNKNOWN" => Status::Unknown,
            _ => return Err(Error::new(Code::UnknownError, state, "")),
        };

        Ok(())
    }
}

const BASE: &str = "https://napi.jibit.ir/ppg/v3/";

impl Jibit {
    async fn purchase(&self, client: &Client, payment: &Payment) -> Result<Body> {
        let url = format!("{BASE}purchases?purchaseId={}", encode(&payment.token));
        let found = self.send(client, Request::get(url)).await?.list(["elements"]);

        found
            .into_iter()
            .next()
            .ok_or_else(|| Error::new(Code::PaymentNotFound, "", ""))
    }

    async fn send(&self, client: &Client, request: Request) -> Result<Response> {
        let access = Access {
            account: &[BASE, &self.api_key],
            login: || self.login(client),
        };
        let res = access.send(client, request).await?;

        if res.ok() { Ok(res) } else { Err(failure(&res)) }
    }

    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let body = json!({ "apiKey": self.api_key, "secretKey": self.secret_key });
        let res = client.send(Request::post(format!("{BASE}tokens")).json(body)).await?;
        let token = res.text(["accessToken"]);

        if token.is_empty() {
            Err(failure(&res))
        } else {
            Ok((token, 86_400))
        }
    }
}

fn failure(res: &Response) -> Error {
    let error = res.list(["errors"]).into_iter().next().unwrap_or_default();
    let bank_code = error.text(["code"]);

    res.failure(code(&bank_code), bank_code, error.text(["message"]))
}
