use async_trait::async_trait;
use laravel::config::Env;
use serde_json::json;

use super::{fields, or, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, Payment, Request, Response, Result, Status,
};

const PAGE: &str = "https://sep.shaparak.ir/OnlinePG/OnlinePG";

/// [Saman Electronic Payment](https://sep.ir) (SEP), and `BluPay` for the terminals that have it. Its
/// documentation is version 3.6 of the internet gateway's guide.
#[derive(Clone, Default)]
pub struct Saman {
    /// The gateway's name, which its variables start with. Empty is `saman`.
    pub name: String,
    /// `SAMAN_TERMINAL_ID`.
    pub terminal_id: String,
}

fn start_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "5" | "21" => Code::InvalidRequest,
        "8" => Code::InvalidIp,
        "10" => Code::PaymentNotFound,
        "11" => Code::NotAllowed,
        "12" => Code::InvalidMerchant,
        _ => return None,
    })
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-2" => Code::PaymentNotFound,
        "-6" => Code::VerifyExpired,
        "-104" => Code::MerchantInactive,
        "-105" => Code::InvalidMerchant,
        "-106" => Code::InvalidIp,
        // A repeat, whose answer has no payment.
        "2" => Code::UnknownResult,
        // The money went back.
        "5" => Code::NotPaid,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Saman {
    fn info(&self) -> Info {
        Info::new(&self.name, "saman", "سامان", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.terminal_id, env, &name, "TERMINAL_ID");

        Ok(())
    }

    /// The customer has 20 minutes to pay.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "action": "token",
            "TerminalId": self.terminal_id,
            "Amount": order.amount,
            "ResNum": order.id,
            "RedirectUrl": order.callback_url,
        });
        let mobile = order.mobile();
        let optional = [("CellNumber", mobile.strip_prefix('0').unwrap_or(mobile))];
        let request = Request::post("https://sep.shaparak.ir/onlinepg/onlinepg");
        let res = client.send(request.json(fields(body, &optional, &order.extra))).await?;
        if res.text(["status"]) != "1" {
            let bank_code = res.text(["errorCode"]);
            return Err(res.failure(start_code(&bank_code), bank_code, res.text(["errorDesc"])));
        }
        payment.token = res.text(["token"]);
        // The header is of the terminals that have BluPay.
        payment.redirect_url = or(res.header("X-IPG-Url").to_owned(), || PAGE.to_owned());
        // GetMethod brings the customer back with a GET.
        payment.redirect_fields = [
            ("Token".to_owned(), payment.token.clone()),
            ("GetMethod".to_owned(), "true".to_owned()),
        ]
        .into();

        Ok(())
    }

    /// Works for 30 minutes after the payment. Saman knows the payment only by the receipt of the
    /// callback.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("ResNum"), &payment.id, "ResNum")?;
            if !callback.get("Token").is_empty() {
                same(callback.get("Token"), &payment.token, "Token")?;
            }
            let (state, status, receipt) = (callback.get("State"), callback.get("Status"), callback.get("RefNum"));
            if status == "1" {
                return Err(Error::new(Code::Canceled, status, state));
            }
            if state != "OK" || receipt.is_empty() {
                return Err(Error::new(Code::NotPaid, status, state));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }

        let res = self.send(client, "VerifyTransaction", payment).await?;
        let bank_code = res.text(["ResultCode"]);
        let amount = res.int(["TransactionDetail", "OrginalAmount"]);
        if bank_code != "0" && (bank_code != "2" || amount == 0) {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["ResultDescription"])));
        }
        payment.took(Money::rial(amount))?;
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["TransactionDetail", "RRN"]);
        payment.card = res.text(["TransactionDetail", "MaskedPan"]);
        payment.card_hash = res.text(["TransactionDetail", "HashedPan"]);
        payment.already_verified = bank_code == "2";

        Ok(())
    }

    /// Works for 50 minutes after the payment.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let res = self.send(client, "ReverseTransaction", payment).await?;
        let bank_code = res.text(["ResultCode"]);
        // A repeat is a reverse whose first answer was lost.
        if bank_code != "0" && bank_code != "2" {
            return Err(res.failure(code(&bank_code), bank_code, res.text(["ResultDescription"])));
        }
        payment.status = Status::Reversed;

        Ok(())
    }
}

impl Saman {
    async fn send(&self, client: &Client, method: &str, payment: &Payment) -> Result<Response> {
        let url = format!("https://sep.shaparak.ir/verifyTxnRandomSessionkey/ipg/{method}");
        let terminal: i64 = self.terminal_id.parse().unwrap_or_default();
        let body = json!({ "RefNum": payment.reference, "TerminalNumber": terminal });

        client.send(Request::post(url).json(body)).await
    }
}
