use std::time::Duration;

use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Map, Value, json};

use super::{encode, fields, joined, number, or, owner, same, same_amount, together};
use crate::client::{keep, newest};
use crate::provider::settings;
use crate::{
    Access, Account, AccountState, Address, Body, Callback, Client, Code, Company, Error, Foreigner, Gateway, Identity,
    Info, Kind, Matching, Member, Money, Order, PayerCheck, Payment, Payout, Person, Photos, Refund, Request, Response,
    Result, Signers, Status,
};

/// [Vandar](https://docs.vandar.io). Payments need `api_key`, and refunds, payouts, and inquiries
/// need `business` and `refresh_token`. One of the two is enough.
#[derive(Clone, Default)]
pub struct Vandar {
    /// The gateway's name, which its variables start with. Empty is `vandar`.
    pub name: String,
    /// `VANDAR_API_KEY`.
    pub api_key: String,
    /// The business's English name in Vandar's panel, `VANDAR_BUSINESS`.
    pub business: String,
    /// The first refresh token, from the panel, `VANDAR_REFRESH_TOKEN`. Vandar replaces it at each
    /// use, and it ends after 10 days without one. The newest is in the cache, so use a cache that
    /// all servers share and that keeps its data.
    pub refresh_token: String,
}

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "IPG_TRANSACTION_AMOUNT_LIMIT_EXCEEDED" => Code::AmountOutOfRange,
        "IPG_DAILY_TRANSACTION_COUNT_LIMIT_EXCEEDED" | "IPG_DAILY_TRANSACTION_AMOUNT_LIMIT_EXCEEDED" => {
            Code::NotAllowed
        }
        "0" => Code::PaymentNotFound,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Vandar {
    fn info(&self) -> Info {
        Info {
            min: Some(Money::rial(1_000)),
            payer_checks: vec![PayerCheck::NationalCode, PayerCheck::Cards],
            hashes_cards: true,
            ..Info::new(
                &self.name,
                "vandar",
                "وندار",
                if self.api_key.is_empty() {
                    Kind::Services
                } else {
                    Kind::Facilitator
                },
            )
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        settings(
            env,
            &name,
            &mut [
                &mut [("API_KEY", &mut self.api_key)],
                &mut [
                    ("BUSINESS", &mut self.business),
                    ("REFRESH_TOKEN", &mut self.refresh_token),
                ],
            ],
        );

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let payer = &order.payer;
        let invalid = |message: &str| Err(Error::new(Code::InvalidRequest, "", message));
        if !payer.national_code.is_empty() && order.mobile().is_empty() {
            return invalid("Vandar checks the national code only with the payer's mobile");
        }
        if payer.cards.len() > 10 {
            return invalid("Vandar takes at most 10 cards");
        }
        let body = json!({ "amount": order.amount, "callback_url": order.callback_url, "factorNumber": order.id });
        let optional = [("mobile_number", order.mobile()), ("description", &order.description)];
        let mut body = fields(body, &optional, &order.extra);
        if !payer.national_code.is_empty() {
            body["national_code"] = json!(payer.national_code);
        }
        if !payer.cards.is_empty() {
            body["valid_card_number"] = json!(payer.cards);
        }
        let res = self.send(client, "send", body).await?;
        if res.text(["status"]) != "1" {
            return Err(failure(&res));
        }
        payment.token = res.text(["token"]);
        payment.redirect_url = format!("https://ipg.vandar.io/v4/{}", payment.token);

        Ok(())
    }

    /// Works for 20 minutes. Vandar answers a verify only once, so the transaction comes first and
    /// tells whether an earlier one was lost.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("token"), &payment.token, "token")?;
            if callback.get("payment_status") != "OK" {
                return Err(Error::new(Code::NotPaid, callback.get("payment_status"), ""));
            }
        }
        let res = self
            .send(client, "transaction", json!({ "token": payment.token }))
            .await?;
        let state = res.text(["code"]);
        match state.as_str() {
            "1" | "2" => {}
            "3" => return Err(Error::new(Code::VerifyExpired, state, res.text(["message"]))),
            "4" => return Err(Error::new(Code::NotPaid, state, res.text(["message"]))),
            _ => return Err(failure(&res)),
        }
        // The amount has the fee too when the customer pays it.
        let amount = res.int(["amount"]).min(payment.amount.rials());
        same_amount(amount, payment, state == "2")?;
        payment.tracking_code = res.text(["transId"]);
        payment.reference = or(res.text(["trackingCode"]), || res.text(["refnumber"]));
        payment.card = res.text(["cardNumber"]);
        payment.card_hash = or(res.text(["cid"]), || res.text(["CID"]));
        payment.already_verified = state == "2";

        if !payment.already_verified {
            let res = self.send(client, "verify", json!({ "token": payment.token })).await?;
            if res.text(["status"]) != "1" {
                return Err(failure(&res));
            }
        }
        payment.status = Status::Paid;

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let res = self
            .send(client, "transaction", json!({ "token": payment.token }))
            .await?;
        payment.status = match res.text(["code"]).as_str() {
            "1" => Status::Pending,
            "2" => Status::Paid,
            "3" | "4" => Status::Failed,
            _ => return Err(failure(&res)),
        };

        Ok(())
    }

    /// From the wallet, and only for the payments that went through Saman or Behpardakht.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        if payment.tracking_code.is_empty() {
            let message = "the payment has no tracking_code, so it was not verified";
            return Err(Error::new(Code::InvalidState, "", message));
        }
        let body = json!({ "amount": refund.amount, "payment_number": number(&refund.id).to_string() });
        let body = fields(body, &[("description", &refund.reason)], &Map::new());
        let path = format!("transaction/{}/refund", encode(&payment.tracking_code));
        let res = self
            .call(client, Request::post(self.url("v3", &path)).json(body))
            .await?;
        // A big refund goes in several parts.
        let parts = one_or_more(&res).into_iter().flat_map(|data| data.list(["results"]));
        refund.tracking_code = joined(parts.map(|part| part.text(["gateway_transaction_id"])));
        if refund.tracking_code.is_empty() {
            return Err(Error::new(Code::UnknownResult, "", "the answer has no refund"));
        }
        refund.status = Status::RefundPending;

        Ok(())
    }

    /// Vandar can't find a refund by the application's id, so when its answer was lost, a person
    /// must look in Vandar's panel.
    async fn refund_status(&self, client: &Client, _: &Payment, refund: &mut Refund) -> Result<()> {
        if refund.tracking_code.is_empty() {
            let message = "look for the refund in Vandar's panel";
            return Err(Error::new(Code::UnknownResult, "", message));
        }
        let mut parts = Vec::new();
        for id in refund.tracking_code.split(',') {
            let url = self.url("v3", &format!("transaction?channel=refund&id={}", encode(id)));
            let res = self.call(client, Request::get(url)).await?;
            let found = one_or_more(&res).into_iter().find(|found| found.text(["id"]) == id);
            let state = found.unwrap_or_default().text(["status"]);
            parts.push(match state.as_str() {
                "2" => Status::Paid,
                "-2" | "3" => Status::Pending,
                "-1" | "-3" | "-4" | "-6" => Status::Failed,
                _ => Status::Unknown,
            });
        }
        refund.status = match together(&parts)? {
            Status::Paid => Status::Refunded,
            Status::Pending => Status::RefundPending,
            other => other,
        };

        Ok(())
    }

    /// From the wallet, or from what `extra` says. The reason is one of the central bank's codes,
    /// such as GDDS for goods, and is required.
    async fn send_payout(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        if payout.reason.is_empty() {
            let message = "Vandar needs a reason, such as GDDS";
            return Err(Error::new(Code::InvalidRequest, "", message));
        }
        if payout.amount.rials() % 10 != 0 {
            let message = "Vandar takes only whole tomans";
            return Err(Error::new(Code::AmountOutOfRange, "", message));
        }
        let body = json!({
            "amount": payout.amount.rials() / 10,
            "iban": payout.iban,
            "track_id": payout.id,
            "reason_code": payout.reason,
        });
        let body = fields(body, &[("description", &payout.description)], &payout.extra);
        let request = Request::post(self.url("v3", "settlement/store")).json(body);
        let res = self.call(client, request).await?;

        settled(payout, &res.list(["data", "settlement"]))
    }

    async fn payout_status(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        let url = self.url("v4", &format!("settlement/{}", encode(&payout.id)));
        let res = self.call(client, Request::get(url)).await?;

        settled(payout, &res.list(["data", "settlements"]))
    }

    /// Only while no part of it has arrived.
    async fn cancel_payout(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        let url = self.url("v4", &format!("settlement/{}", encode(&payout.id)));
        let request = Request::delete(url).json(json!({ "cancel_mode": "ALL" }));
        let res = self.call(client, request).await?;

        settled(payout, &res.list(["data", "settlements"]))
    }

    /// What the wallet can pay out.
    async fn balance(&self, client: &Client) -> Result<Money> {
        let res = self.call(client, Request::get(self.url("v2", "balance"))).await?;

        Ok(Money::toman(res.int(["data", "wallet_deductible_amount"])))
    }

    /// For a card it asks twice, with two fees.
    async fn account_of(&self, client: &Client, card_or_iban: &str) -> Result<Account> {
        let mut iban = card_or_iban.to_owned();
        if !iban.starts_with("IR") {
            let body = json!({ "card_number": card_or_iban });
            iban = self.inquire(client, "card-to-iban", body).await?.text(["iban"]);
        }
        let data = self.inquire(client, "iban", json!({ "iban": iban })).await?;
        let active = data.text(["account_description"]) == "حساب فعال است";

        Ok(Account {
            iban,
            bank: data.text(["bank_name"]),
            number: data.text(["account_number"]),
            owners: data.list(["account_owners"]).iter().map(owner).collect(),
            state: active.then_some(AccountState::Active),
            ..Account::default()
        })
    }

    /// A national code with a mobile number (Shahkar), an IBAN, or a name and birth date, and a
    /// card with a mobile number.
    async fn match_person(&self, client: &Client, person: &Person) -> Result<Matching> {
        let given = person.given();
        let (service, body) = match given.as_str() {
            "national_code,mobile" => (
                "shahkar",
                json!({ "national_code": person.national_code, "mobile": person.mobile }),
            ),
            "national_code,iban" => (
                "match-national-code-iban",
                json!({ "national_code": person.national_code, "iban": person.iban }),
            ),
            "mobile,card" => (
                "match-mobile-card",
                json!({ "mobile": person.mobile, "card_number": person.card }),
            ),
            "national_code,birth_date,first_name,last_name" => (
                "kyc",
                json!({
                    "national_code": person.national_code,
                    "birthday": person.birth_date,
                    "first_name": person.first_name,
                    "last_name": person.last_name,
                }),
            ),
            _ => {
                let message = format!("Vandar can't compare {given}");
                return Err(Error::new(Code::Unsupported, "", message));
            }
        };

        match self.inquire(client, service, body).await {
            Ok(data) if service == "kyc" => Ok(Matching::names(data.int(["similarity_percentage"]))),
            Ok(data) => Ok(Matching::new(
                data.text(["status"]) == "MATCHED" || data.text(["result"]) == "MATCH",
            )),
            Err(error) if error.bank_code == "UNMATCHED" => Ok(Matching::new(false)),
            Err(error) => Err(error),
        }
    }

    async fn identity_of(&self, client: &Client, national_code: &str, birth_date: &str) -> Result<Identity> {
        let body = json!({ "national_code": national_code, "birth_date": birth_date, "inquiry_type": "normal" });
        let data = self.inquire(client, "nid", body).await?;

        Ok(Identity {
            first_name: data.text(["first_name"]),
            last_name: data.text(["last_name"]),
            father_name: data.text(["father_name"]),
            gender: data.text(["gender"]),
            alive: data.text(["aliveness"]) == "alive",
        })
    }

    async fn address_of(&self, client: &Client, postal_code: &str) -> Result<Address> {
        let body = json!({ "postal_code": postal_code });
        let data = self.inquire(client, "postal-code", body).await?;
        let text = |field| data.text([field]).trim().to_owned();
        let numbered = |name: &str, field| {
            let value = text(field);
            let number = value.strip_suffix(".0").unwrap_or(&value);
            if number.is_empty() {
                String::new()
            } else {
                format!("{name} {number}")
            }
        };
        let parts = [
            text("village"),
            text("parish"),
            text("pre_avenue"),
            text("avenue"),
            numbered("پلاک", "house_no"),
            text("building_name"),
            numbered("طبقه", "floor_no"),
        ];

        Ok(Address {
            province: text("state"),
            city: or(text("location"), || text("town_ship")),
            text: parts
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join("، "),
        })
    }

    async fn photos_of(&self, client: &Client, national_code: &str, birth_date: &str) -> Result<Photos> {
        let body = json!({ "national_code": national_code, "birth_date": birth_date });
        let mut photos = Photos::default();
        for image in self.inquire(client, "nid-image", body).await?.list(["images"]) {
            match image.text(["type"]).as_str() {
                "Card" => photos.card = image.text(["image"]),
                "Cert" => photos.certificate = image.text(["image"]),
                _ => {}
            }
        }
        if photos == Photos::default() {
            return Err(Error::new(Code::NotFound, "image_not_found", ""));
        }

        Ok(photos)
    }

    async fn foreigner_of(&self, client: &Client, fida: &str) -> Result<Foreigner> {
        let data = self.inquire(client, "fida", json!({ "fida_code": fida })).await?;

        Ok(Foreigner {
            first_name: data.text(["first_name"]),
            last_name: data.text(["last_name"]),
            father_name: data.text(["father_name"]),
            birth_date: day(&data, "birth_date"),
            gender: data.text(["gender"]).to_lowercase(),
            nationality: data.text(["nationality_name"]),
            province: data.text(["province_name"]),
        })
    }

    async fn company_of(&self, client: &Client, national_id: &str) -> Result<Company> {
        let body = json!({ "company_national_id": national_id });
        let data = self.inquire(client, "company-information", body).await?;

        Ok(Company {
            national_id: data.text(["national_id"]),
            name: data.text(["name"]),
            kind: data.text(["company_type"]),
            register_number: data.text(["register_number"]),
            register_date: data.text(["register_date"]),
            postal_code: data.text(["post_code"]),
            address: data.text(["address"]),
        })
    }

    /// Vandar doesn't tell the national codes of the board.
    async fn signers_of(&self, client: &Client, national_id: &str) -> Result<Signers> {
        let body = json!({ "company_national_id": national_id });
        let data = self.inquire(client, "company-signature", body).await?;
        let member = |member: &Body| Member {
            name: member.text(["name"]),
            national_code: String::new(),
            position: member.text(["position_name"]),
            start_date: day(member, "start_date"),
            end_date: day(member, "end_date"),
        };

        Ok(Signers {
            rule: data.text(["obligatory_signature_holders"]),
            members: data.list(["board_members"]).iter().map(member).collect(),
        })
    }
}

/// The date of a time such as 2001-01-06T00:00:00.
fn day(data: &Body, field: &str) -> String {
    data.text([field]).split('T').next().unwrap_or_default().to_owned()
}

fn failure(res: &Response) -> Error {
    let message = or(res.text(["message"]), || {
        res.list(["errors"])
            .first()
            .map(|error| error.text([]))
            .unwrap_or_default()
    });
    let bank_code = res.text(["code"]);

    res.failure(code(&bank_code), bank_code, message)
}

impl Vandar {
    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Response> {
        body["api_key"] = json!(self.api_key);

        client
            .send(Request::post(format!("https://ipg.vandar.io/api/v4/{method}")).json(body))
            .await
    }

    /// An address of the business API.
    fn url(&self, version: &str, path: &str) -> String {
        format!("{BASE}{version}/business/{}/{path}", encode(&self.business))
    }

    /// The data of an inquiry. Vandar answers 400 when it finds nothing.
    async fn inquire(&self, client: &Client, service: &str, body: Value) -> Result<Body> {
        let url = self.url("v3", &format!("customers/inquiry/{service}"));
        let res = self.answer(client, Request::post(url).json(body)).await?;
        if res.ok() {
            return Ok(res.at(["data"]));
        }
        let mut error = service_failure(&res);
        if error.code == Code::UnknownError && res.status == 400 {
            error.code = Code::NotFound;
        }

        Err(error)
    }

    async fn call(&self, client: &Client, request: Request) -> Result<Response> {
        let res = self.answer(client, request).await?;

        if res.ok() { Ok(res) } else { Err(service_failure(&res)) }
    }

    async fn answer(&self, client: &Client, request: Request) -> Result<Response> {
        if self.refresh_token.is_empty() {
            let message = "this needs Vandar's business and refresh_token";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        let access = Access {
            account: &[BASE, &self.business, &self.refresh_token],
            login: || self.login(client),
        };

        access.send(client, request).await
    }

    /// Vandar replaces the refresh token too, and the old one ends.
    async fn login(&self, client: &Client) -> Result<(String, i64)> {
        let refresh_token = newest(&self.refresh_token).await;
        let request = Request::post(format!("{BASE}v3/refreshtoken")).json(json!({ "refreshtoken": refresh_token }));
        let res = client.send(request).await?;
        let token = res.text(["access_token"]);
        if token.is_empty() {
            return Err(service_failure(&res));
        }
        let next = or(res.text(["refresh_token"]), || refresh_token);
        keep(&self.refresh_token, &next, Duration::from_secs(10 * 86_400)).await;

        Ok((token, res.int(["expires_in"]).max(3600)))
    }
}

const BASE: &str = "https://api.vandar.io/";

/// The codes of the business API: refunds, payouts, and inquiries.
fn service_code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "business_not_found" => Code::InvalidMerchant,
        "business_inactive" => Code::MerchantInactive,
        "permission_denied" | "iban_in_black_list" | "reached_iban_daily_limit" => Code::NotAllowed,
        "unprocessable_entity" | "refund_validation_failed" => Code::InvalidRequest,
        "not_enough_resource"
        | "insufficient_fee_wallet_balance"
        | "insufficient_wallet_balance"
        | "refund_insufficient_balance" => Code::InsufficientBalance,
        "refund_amount_below_minimum" => Code::AmountOutOfRange,
        "refund_amount_exceeds_transaction" | "refund_amount_exceeds_remaining" => Code::RefundExceedsPayment,
        "refund_invalid_transaction_status" | "refund_unsupported_port" => Code::RefundNotAllowed,
        "refund_transaction_not_found" => Code::PaymentNotFound,
        "refund_fee_calculation_failed" => Code::RefundFailed,
        "refund_service_error" | "iban_inquiry_problem" | "server_error" | "PROVIDER_ERROR" => Code::GatewayError,
        _ => return None,
    })
}

fn service_failure(res: &Response) -> Error {
    let bank_code = res.text(["code"]);
    let message = or(res.text(["message"]), || {
        or(res.text(["error"]), || res.text(["errors", "error"]))
    });
    for field in ["track_id", "payment_number"] {
        if let Some(wrong) = res.list(["errors", field]).first() {
            // Both are made here, so the only thing wrong is that Vandar has it.
            return Error::new(Code::DuplicateOrder, bank_code, or(wrong.text([]), || message));
        }
    }
    // Vandar says what it didn't find. Any other page of this status isn't its answer.
    if bank_code.is_empty() && !message.is_empty() && res.status == 404 {
        return Error::new(Code::NotFound, "HTTP 404", message);
    }

    res.failure(service_code(&bank_code), bank_code, message)
}

/// Vandar writes data as an object or as a list of them.
fn one_or_more(res: &Response) -> Vec<Body> {
    let list = res.list(["data"]);

    if list.is_empty() { vec![res.at(["data"])] } else { list }
}

fn settled(payout: &mut Payout, settlements: &[Body]) -> Result<()> {
    let text = |field| joined(settlements.iter().map(|part| part.text([field])));
    payout.tracking_code = or(text("transaction_id"), || payout.tracking_code.clone());
    payout.reference = or(text("tracking_code"), || payout.reference.clone());
    let parts: Vec<_> = settlements
        .iter()
        .map(|part| match part.text(["status"]).as_str() {
            "PENDING" | "INIT" => Status::Pending,
            "DONE" => Status::Paid,
            "CANCELED" => Status::Canceled,
            "RETURNED" | "FAILED" => Status::Failed,
            _ => Status::Unknown,
        })
        .collect();
    payout.status = together(&parts)?;

    Ok(())
}
