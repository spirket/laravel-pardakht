use async_trait::async_trait;
use laravel::config::Env;
use serde_json::Value;

use super::{number, same, tehran};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Refund, Request, Result, Soap, Status,
};

/// Behpardakht Mellat.
///
/// This follows the guide of Behpardakht itself, version 1.29.
#[derive(Clone, Default)]
pub struct Mellat {
    /// The gateway's name, which its variables start with. Empty is `mellat`.
    pub name: String,
    /// `MELLAT_TERMINAL_ID`.
    pub terminal_id: String,
    /// `MELLAT_USERNAME`.
    pub username: String,
    /// `MELLAT_PASSWORD`.
    pub password: String,
}

const HOST: &str = "https://bpm.shaparak.ir/pgwchannel/";

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "17" => Code::Canceled,
        "21" | "418" => Code::InvalidMerchant,
        "23" => Code::NotAllowed,
        "24" => Code::InvalidCredentials,
        "25" => Code::AmountOutOfRange,
        "31" | "34" | "61" | "416" => Code::GatewayError,
        "32" | "35" | "417" => Code::InvalidRequest,
        "41" | "51" => Code::DuplicateOrder,
        "42" | "47" | "54" | "55" => Code::PaymentNotFound,
        "44" | "45" | "46" => Code::InvalidState,
        "48" | "415" => Code::NotPaid,
        "49" => Code::RefundNotFound,
        "62" => Code::InvalidCallbackUrl,
        "421" => Code::InvalidIp,
        _ => return None,
    })
}

/// What means something else for a refund. The other errors of the bank's side stay uncertain.
fn refund_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "12" => Code::InsufficientBalance,
        "19" => Code::RefundExceedsPayment,
        "46" | "47" => Code::RefundNotAllowed, // it was not settled
        "111" | "112" | "113" => Code::GatewayError,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Mellat {
    fn info(&self) -> Info {
        Info::new(&self.name, "mellat", "به‌پرداخت ملت", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.terminal_id, env, &name, "TERMINAL_ID");
        setting(&mut self.username, env, &name, "USERNAME");
        setting(&mut self.password, env, &name, "PASSWORD");

        Ok(())
    }

    /// The order's extra can have the `payerId`.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let payer = order.extra.get("payerId").and_then(Value::as_str).unwrap_or("0");
        let own = [
            ("amount", order.amount.rials().to_string()),
            ("localDate", tehran("%Y%m%d")),
            ("localTime", tehran("%H%M%S")),
            ("additionalData", order.description.clone()),
            ("callBackUrl", order.callback_url.clone()),
            ("payerId", payer.to_owned()),
        ];
        let (bank_code, token) = self.call(client, "bpPayRequest", &order.id, own).await?;
        check(&bank_code, &[])?;
        payment.redirect_url = format!("{HOST}startpay.mellat");
        payment.redirect_fields = [("RefId".to_owned(), token.clone())].into();
        if !order.customer.mobile.is_empty() {
            let mobile = order.customer.mobile.clone();
            payment.redirect_fields.insert("MobileNo".to_owned(), mobile);
        }
        payment.token = token;

        Ok(())
    }

    /// Without settle after it, the money goes back.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("RefId"), &payment.token, "RefId")?;
            let bank_code = callback.get("ResCode");
            if bank_code != "0" {
                let code = if bank_code == "17" {
                    Code::Canceled
                } else {
                    Code::NotPaid
                };
                return Err(Error::new(code, bank_code, ""));
            }
            let id = number(&payment.id).to_string();
            same(callback.get("SaleOrderId"), &id, "SaleOrderId")?;
            let receipt = callback.get("SaleReferenceId");
            if receipt.is_empty() {
                return Err(Error::new(Code::NotPaid, "", "the callback has no SaleReferenceId"));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
            payment.card = callback.get("CardHolderPan").to_owned();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let bank_code = self.sale(client, "bpVerifyRequest", payment).await?;
        check(&bank_code, &["43", "45"])?;
        payment.status = if bank_code == "45" {
            Status::Paid
        } else {
            Status::Verified
        };
        payment.already_verified = bank_code != "0";
        payment.tracking_code.clone_from(&payment.reference);

        Ok(())
    }

    /// Calling it again is no error.
    async fn settle(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        check(&self.sale(client, "bpSettleRequest", payment).await?, &["45"])?;
        payment.status = Status::Paid;

        Ok(())
    }

    /// Works before the payment is settled, up to 3 hours after verify.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        check(&self.sale(client, "bpReversalRequest", payment).await?, &["48"])?;
        payment.status = Status::Reversed;

        Ok(())
    }

    /// Mellat finds the payment by the receipt, which only the callback has.
    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let bank_code = self.sale(client, "bpInquiryRequest", payment).await?;
        check(&bank_code, &["43", "44", "45", "46", "48"])?;
        payment.status = match bank_code.as_str() {
            "44" => Status::Pending, // not verified
            "45" => Status::Paid,
            "48" => Status::Reversed,
            _ => Status::Verified, // and not settled
        };

        Ok(())
    }

    /// Only for a settled payment. The refund's id must be another number than the ids of the orders.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        if payment.reference.is_empty() {
            let message = "the payment has no reference, so it was not verified";
            return Err(Error::new(Code::InvalidState, "", message));
        }
        let own = [
            ("saleOrderId", number(&payment.id).to_string()),
            ("saleReferenceId", payment.reference.clone()),
            ("refundAmount", refund.amount.rials().to_string()),
        ];
        let (bank_code, receipt) = self.call(client, "bpRefundRequest", &refund.id, own).await?;
        if let Some(code) = refund_code(&bank_code) {
            return Err(Error::new(code, bank_code, ""));
        }
        check(&bank_code, &[])?;
        refund.status = Status::Refunded;
        refund.tracking_code = receipt.trim().to_owned();

        Ok(())
    }

    /// Mellat finds a refund by the number that only the answer of refund has.
    async fn refund_status(&self, client: &Client, _: &Payment, refund: &mut Refund) -> Result<()> {
        if refund.tracking_code.is_empty() {
            let message = "the refund has no tracking_code: look for it in Mellat's panel";
            return Err(Error::new(Code::UnknownResult, "", message));
        }
        let own = [
            ("refundOrderId", number(&refund.id).to_string()),
            ("refundReferenceId", refund.tracking_code.clone()),
        ];
        check(
            &self.call(client, "bpRefundInquiryRequest", &refund.id, own).await?.0,
            &[],
        )?;
        refund.status = Status::Refunded;

        Ok(())
    }
}

/// `done` has the codes of what an earlier call did.
fn check(bank_code: &str, done: &[&str]) -> Result<()> {
    if bank_code == "0" || done.contains(&bank_code) {
        return Ok(());
    }

    Err(Error::new(code(bank_code).unwrap_or(Code::UnknownError), bank_code, ""))
}

impl Mellat {
    async fn sale(&self, client: &Client, method: &'static str, payment: &Payment) -> Result<String> {
        let own = [
            ("saleOrderId", number(&payment.id).to_string()),
            ("saleReferenceId", payment.reference.clone()),
        ];

        Ok(self.call(client, method, &payment.id, own).await?.0)
    }

    /// Returns the two parts of the answer, such as `0,AF82041a2Bf68989c7ff9`.
    async fn call<const N: usize>(
        &self,
        client: &Client,
        method: &'static str,
        id: &str,
        own: [(&'static str, String); N],
    ) -> Result<(String, String)> {
        let mut fields = vec![
            ("terminalId", self.terminal_id.clone()),
            ("userName", self.username.clone()),
            ("userPassword", self.password.clone()),
            ("orderId", number(id).to_string()),
        ];
        fields.extend(own);
        let call = Soap {
            namespace: "http://interfaces.core.sw.bps.com/",
            method,
            wrapper: "",
            fields,
        };
        let res = client
            .send(Request::post(format!("{HOST}services/pgw")).soap(call))
            .await?;
        let answer = res.text(["return"]);
        if answer.is_empty() {
            return Err(Error::new(Code::GatewayError, "", res.text(["faultstring"])));
        }
        let (bank_code, token) = answer.split_once(',').unwrap_or((&answer, ""));

        Ok((bank_code.to_owned(), token.to_owned()))
    }
}
