use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Value, json};

use super::{fields, form, or, same};
use crate::provider::settings;
use crate::{
    Account, Address, Body, Callback, Client, Code, Error, Gateway, Identity, Info, Kind, Matching, Money, Order,
    PayerCheck, Payment, Payout, Person, Request, Response, Result, Status,
};

/// [NextPay](https://nextpay.org/nx/docs), with its [payouts](https://nextpay.org/nx/docs-withdraw)
/// and [inquiries](https://nextpay.org/nx/docs-inquiry). Payments need `api_key`, payouts need `wid`
/// and `auth`, and inquiries need `inquiry_api`. One of the three is enough.
#[derive(Clone, Default)]
pub struct NextPay {
    /// The gateway's name, which its variables start with. Empty is `nextpay`.
    pub name: String,
    /// `NEXTPAY_API_KEY`.
    pub api_key: String,
    /// `NEXTPAY_WID`, the number of the payout service in NextPay's panel.
    pub wid: String,
    /// `NEXTPAY_AUTH`, the secret of the payout service.
    pub auth: String,
    /// `NEXTPAY_INQUIRY_API`.
    pub inquiry_api: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-1" | "-3" => Code::InProgress,
        "-2" => Code::NotPaid,
        "-4" => Code::Canceled,
        "-20" | "-21" | "-22" | "-23" | "-26" | "-27" | "-28" | "-29" | "-46" | "-60" | "-61" | "-62" | "-63"
        | "-64" | "-65" | "-66" | "-67" | "-68" | "-69" | "-70" | "-71" => Code::InvalidRequest,
        "-24" => Code::AmountMismatch,
        "-25" | "-49" | "-90" => Code::InvalidState,
        "-30" => Code::AmountOutOfRange,
        "-31" | "-40" | "-43" | "-45" | "-52" => Code::MerchantInactive,
        "-32" | "-73" => Code::InvalidCallbackUrl,
        "-33" | "-35" | "-39" | "-47" => Code::InvalidCredentials,
        "-34" | "-37" | "-38" => Code::PaymentNotFound,
        "-42" | "-44" | "-72" => Code::GatewayError,
        "-48" | "-94" => Code::NotAllowed,
        "-50" | "-51" => Code::InvalidMerchant,
        "-91" | "-92" | "-93" => Code::RefundFailed,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for NextPay {
    fn info(&self) -> Info {
        let kind = if self.api_key.is_empty() {
            Kind::Services
        } else {
            Kind::Facilitator
        };

        Info {
            payer_checks: vec![PayerCheck::Card],
            ..Info::new(&self.name, "nextpay", "نکست‌پی", kind)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        settings(
            env,
            &name,
            &mut [
                &mut [("API_KEY", &mut self.api_key)],
                &mut [("WID", &mut self.wid), ("AUTH", &mut self.auth)],
                &mut [("INQUIRY_API", &mut self.inquiry_api)],
            ],
        );

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "order_id": order.id,
            "amount": order.amount,
            "currency": "IRR",
            "callback_uri": order.callback_url,
        });
        let optional = [
            ("customer_phone", order.mobile()),
            ("payer_name", &order.customer.name),
            ("payer_desc", &order.description),
        ];
        let mut body = fields(body, &optional, &order.extra);
        if let Some(card) = order.payer.card() {
            body["allowed_card"] = json!(card);
        }
        let res = self.send(client, "token", "-1", body).await?;
        payment.token = res.text(["trans_id"]);
        payment.redirect_url = format!("https://nextpay.org/nx/gateway/payment/{}", payment.token);

        Ok(())
    }

    /// Works for 10 minutes. The callback doesn't tell how it went, so NextPay is always asked.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("trans_id"), &payment.token, "trans_id")?;
        }
        let res = self.send(client, "verify", "0", transaction(payment)).await?;
        payment.status = Status::Paid;
        payment.tracking_code = res.text(["Shaparak_Ref_Id"]);
        payment.card = res.text(["card_holder"]);

        Ok(())
    }

    /// Works for 20 minutes after verify.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let mut body = transaction(payment);
        body["refund_request"] = json!("yes_money_back");
        self.send(client, "verify", "-90", body).await?;
        payment.status = Status::Reversed;

        Ok(())
    }

    /// From the balance, which also pays the fee. NextPay needs the name of the account's owner in
    /// `extra`, under `name`.
    async fn send_payout(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        if payout
            .extra
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .is_empty()
        {
            let message = "NextPay needs the name of the account's owner in extra";
            return Err(Error::new(Code::InvalidRequest, "", message));
        }
        let taken = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
        if !payout.id.bytes().all(taken) {
            let message = "NextPay takes only letters, digits, - and _ in the id";
            return Err(Error::new(Code::InvalidRequest, "", message));
        }
        let body = json!({
            "amount": payout.amount,
            "currency": "IRR",
            "sheba": payout.iban.trim_start_matches("IR"),
            "tracker": payout.id,
        });
        let body = fields(body, &[], &payout.extra);
        payout.tracking_code = self.pay(client, "checkout_withoutfee", body).await?.text(["trace"]);

        Ok(())
    }

    /// NextPay explains only the status `Completed`. Any other is [`Code::UnknownResult`] with
    /// NextPay's own word, and the payout keeps its status.
    async fn payout_status(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        let body = json!({ "tracker": payout.id });
        let res = self.pay(client, "get_checkout_status_tracker", body).await?;
        payout.tracking_code = or(res.text(["checkoutId"]), || payout.tracking_code.clone());
        payout.reference = or(res.text(["trackingNumber"]), || payout.reference.clone());
        let status = res.text(["status"]);
        if status != "Completed" {
            return Err(Error::new(Code::UnknownResult, status, res.text(["statusDescription"])));
        }
        payout.status = Status::Paid;

        Ok(())
    }

    /// What can be paid out.
    async fn balance(&self, client: &Client) -> Result<Money> {
        let res = self.pay(client, "get_balance", json!({})).await?;

        Ok(Money::rial(res.int(["withdrawableBalanceIRR"])))
    }

    /// Only of a card. NextPay doesn't document what it answers for an IBAN.
    async fn account_of(&self, client: &Client, card_or_iban: &str) -> Result<Account> {
        if card_or_iban.starts_with("IR") {
            let message = "NextPay finds only the account of a card";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        let data = self
            .inquire(client, "fullcard", json!({ "card": card_or_iban }))
            .await?;
        let mut iban = data.text(["iban"]);
        if !iban.is_empty() && !iban.starts_with("IR") {
            iban.insert_str(0, "IR");
        }

        Ok(Account {
            iban,
            owners: Some(data.text(["name"]))
                .filter(|name| !name.is_empty())
                .into_iter()
                .collect(),
            ..Account::default()
        })
    }

    /// A national code with a mobile number (Shahkar).
    async fn match_person(&self, client: &Client, person: &Person) -> Result<Matching> {
        let given = person.given();
        if given != "national_code,mobile" {
            let message = format!("NextPay can't compare {given}");
            return Err(Error::new(Code::Unsupported, "", message));
        }
        let body = json!({ "national_id": person.national_code, "mobile": person.mobile });

        Ok(Matching::new(
            self.inquire(client, "shahkar", body).await?.is_true(["match"]),
        ))
    }

    async fn identity_of(&self, client: &Client, national_code: &str, birth_date: &str) -> Result<Identity> {
        let body = json!({
            "national_id": national_code,
            "birth_year": birth_date[..4],
            "birth_month": birth_date[4..6],
            "birth_day": birth_date[6..],
        });
        let data = self.inquire(client, "sabtahval", body).await?;
        if !data.is_true(["match"]) {
            let message = "the national code and the birth date don't belong together";
            return Err(Error::new(Code::NotFound, "", message));
        }

        Ok(Identity {
            first_name: data.text(["first_name"]),
            last_name: data.text(["last_name"]),
            father_name: data.text(["father_name"]),
            alive: data.text(["is_alive"]) == "1",
            ..Identity::default()
        })
    }

    /// NextPay has no addresses.
    async fn address_of(&self, _: &Client, _: &str) -> Result<Address> {
        Err(Error::new(Code::Unsupported, "", "NextPay has no addresses"))
    }
}

fn inquiry_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "400" => Code::InvalidRequest,
        "402" => Code::InsufficientBalance,
        "403" => Code::InvalidCredentials,
        "503" => Code::GatewayError,
        _ => return None,
    })
}

fn transaction(payment: &Payment) -> Value {
    json!({ "trans_id": payment.token, "amount": payment.amount, "currency": "IRR" })
}

impl NextPay {
    async fn pay(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        if self.wid.is_empty() {
            return Err(Error::new(Code::Unsupported, "", "this needs NextPay's wid and auth"));
        }
        body["wid"] = json!(self.wid);
        body["auth"] = json!(self.auth);

        // NextPay has no list of codes for its payouts.
        service(client, &format!("gateway/{method}"), |_| None, body).await
    }

    /// The data of an inquiry.
    async fn inquire(&self, client: &Client, method: &str, mut body: Value) -> Result<Body> {
        if self.inquiry_api.is_empty() {
            return Err(Error::new(Code::Unsupported, "", "this needs NextPay's inquiry_api"));
        }
        body["inquiry_api"] = json!(self.inquiry_api);
        let res = service(client, &format!("inquiry/{method}"), inquiry_code, body).await?;

        Ok(res.at(["data"]))
    }

    /// Returns the answer when its code is `ok`, which differs per call.
    async fn send(&self, client: &Client, method: &str, ok: &str, mut body: Value) -> Result<Response> {
        body["api_key"] = json!(self.api_key);
        let request = Request::post(format!("https://nextpay.org/nx/gateway/{method}")).form(form(body));
        let res = client.send(request).await?;
        let bank_code = res.text(["code"]);
        if bank_code == ok {
            return Ok(res);
        }

        Err(res.failure(code(&bank_code), bank_code, res.text(["message"])))
    }
}

async fn service(client: &Client, path: &str, known: fn(&str) -> Option<Code>, body: Value) -> Result<Response> {
    let request = Request::post(format!("https://nextpay.org/nx/{path}")).form(form(body));
    let res = client.send(request).await?;
    let bank_code = res.text(["code"]);
    if bank_code == "200" {
        return Ok(res);
    }

    Err(res.failure(
        known(&bank_code),
        bank_code,
        or(res.text(["message"]), || res.text(["error"])),
    ))
}
