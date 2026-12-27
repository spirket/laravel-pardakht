use async_trait::async_trait;
use laravel::config::Env;

use super::{encode, number, or, same};
use crate::provider::setting;
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Order, Payment, Request, Response, Result, Soap, Status,
};

/// Parsian (PEC).
///
/// This follows the packages that work with it.
#[derive(Clone, Default)]
pub struct Parsian {
    /// The gateway's name, which its variables start with. Empty is `parsian`.
    pub name: String,
    /// `PARSIAN_PIN`.
    pub pin: String,
}

const SALE: &str = "https://pec.Shaparak.ir/NewIPGServices/Sale/SaleService";
const CONFIRM: &str = "https://pec.Shaparak.ir/NewIPGServices/Confirm/ConfirmService";
const REVERSAL: &str = "https://pec.Shaparak.ir/NewIPGServices/Reversal/ReversalService";

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1552" | "-1530" | "-108" | "-107" | "-103" | "58" => Code::NotAllowed,
        "-1550" | "-1549" => Code::InvalidState,
        "-1531" | "-102" => Code::NotPaid,
        "-1528" | "-131" => Code::PaymentNotFound,
        "-1000" | "-1" => Code::GatewayError,
        "-138" => Code::Canceled,
        "-132" | "-111" | "61" => Code::AmountOutOfRange,
        "-130" => Code::VerifyExpired,
        "-128" => Code::InvalidIp,
        "-127" => Code::InvalidCallbackUrl,
        "-126" | "3" => Code::InvalidMerchant,
        "-121" | "-120" | "-118" | "-117" | "-116" | "-113" => Code::InvalidRequest,
        "-112" => Code::DuplicateOrder,
        "-101" => Code::InvalidMerchantOrIp,
        "-100" => Code::MerchantInactive,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Parsian {
    fn info(&self) -> Info {
        Info::new(&self.name, "parsian", "پارسیان", Kind::Bank)
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.pin, env, &name, "PIN");

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let own = [
            ("Amount", order.amount.rials().to_string()),
            ("OrderId", number(&order.id).to_string()),
            ("CallBackUrl", order.callback_url.clone()),
            ("AdditionalData", order.description.clone()),
            ("Originator", order.customer.mobile.clone()),
        ];
        let res = self.call(client, SALE, "SalePaymentRequest", own).await?;
        if res.text(["Status"]) != "0" || res.int(["Token"]) == 0 {
            return Err(failed(&res));
        }
        payment.token = res.text(["Token"]);
        payment.redirect_url = format!("https://pec.shaparak.ir/NewIPG/?Token={}", encode(&payment.token));

        Ok(())
    }

    /// Parsian's answer has no amount: it is the one that the token was made for.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("Token"), &payment.token, "Token")?;
            let bank_code = callback.get("status");
            if bank_code != "0" {
                let code = if bank_code == "-138" {
                    Code::Canceled
                } else {
                    Code::NotPaid
                };
                return Err(Error::new(code, bank_code, ""));
            }
        }
        let own = [("Token", payment.token.clone())];
        let res = self.call(client, CONFIRM, "ConfirmPayment", own).await?;
        let status = res.text(["Status"]);
        if status == "-1531" && callback.is_none() {
            return Err(Error::new(Code::InProgress, status, res.text(["Message"])));
        }
        payment.already_verified = status == "-1533" || status == "2";
        if !payment.already_verified && (status != "0" || res.int(["RRN"]) <= 0) {
            return Err(failed(&res));
        }
        payment.status = Status::Paid;
        payment.tracking_code = or(res.text(["RRN"]), || {
            callback.map_or("", |callback| callback.get("RRN")).to_owned()
        });
        payment.card = res.text(["CardNumberMasked"]);

        Ok(())
    }

    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let own = [("Token", payment.token.clone())];
        let res = self.call(client, REVERSAL, "ReversalRequest", own).await?;
        // -1551 is a reverse whose first answer was lost.
        if !["0", "-1551"].contains(&res.text(["Status"]).as_str()) {
            return Err(failed(&res));
        }
        payment.status = Status::Reversed;

        Ok(())
    }
}

fn failed(res: &Response) -> Error {
    let status = res.text(["Status"]);
    let bank_code = if status == "0" { String::new() } else { status };

    res.failure(
        code(&bank_code),
        bank_code,
        or(res.text(["Message"]), || res.text(["faultstring"])),
    )
}

impl Parsian {
    async fn call<const N: usize>(
        &self,
        client: &Client,
        namespace: &'static str,
        method: &'static str,
        own: [(&'static str, String); N],
    ) -> Result<Response> {
        let mut fields = vec![("LoginAccount", self.pin.clone())];
        fields.extend(own);
        let call = Soap {
            namespace,
            method,
            wrapper: "requestData",
            fields,
        };
        // The address is the namespace in small letters.
        let url = format!("{}.asmx", namespace.replace("Shaparak", "shaparak"));

        client.send(Request::post(url).soap(call)).await
    }
}
