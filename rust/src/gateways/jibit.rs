use async_trait::async_trait;
use laravel::config::Env;
use serde_json::json;
use sha2::{Digest, Sha256};

use super::{encode, fields, joined, or, owner, same, same_amount, together};
use crate::client::hex;
use crate::provider::{payer_checks, settings, variable};
use crate::{
    Access, Account, AccountState, Address, Body, Callback, Client, Code, Company, Error, Foreigner, Gateway, Identity,
    Info, Kind, Matching, Member, Money, Order, PayerCheck, Payment, Payout, Person, Refund, Request, Response, Result,
    Signers, Status,
};

/// [Jibit's payment gateway](https://napi.jibit.ir/ppg/v3/static/docs) (PPG), and
/// its [inquiries and payouts](https://developers.jibit.ir) (IDE and Cobank). Each has its own keys,
/// and one of them is enough. The payment gateway takes an order's id only once.
#[derive(Clone, Default)]
pub struct Jibit {
    /// The gateway's name, which its variables start with. Empty is `jibit`.
    pub name: String,
    /// `JIBIT_API_KEY`.
    pub api_key: String,
    /// `JIBIT_SECRET_KEY`.
    pub secret_key: String,
    /// The inquiries' key, `JIBIT_INQUIRY_API_KEY`.
    pub inquiry_api_key: String,
    /// `JIBIT_INQUIRY_SECRET_KEY`.
    pub inquiry_secret_key: String,
    /// The payouts' key, `JIBIT_PAYOUT_API_KEY`.
    pub payout_api_key: String,
    /// `JIBIT_PAYOUT_SECRET_KEY`.
    pub payout_secret_key: String,
    /// The account that payouts leave, `JIBIT_PAYOUT_IBAN`. The balance needs it.
    pub payout_iban: String,
    /// What Jibit turned on for the account to check of an order's payer,
    /// `JIBIT_PAYER_CHECKS`: `national_code,cards`.
    pub payer_checks: Vec<PayerCheck>,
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
            payer_checks: self.payer_checks.clone(),
            ..Info::new(
                &self.name,
                "jibit",
                "جیبیت",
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
                &mut [("API_KEY", &mut self.api_key), ("SECRET_KEY", &mut self.secret_key)],
                &mut [
                    ("INQUIRY_API_KEY", &mut self.inquiry_api_key),
                    ("INQUIRY_SECRET_KEY", &mut self.inquiry_secret_key),
                ],
                &mut [
                    ("PAYOUT_API_KEY", &mut self.payout_api_key),
                    ("PAYOUT_SECRET_KEY", &mut self.payout_secret_key),
                ],
            ],
        );
        if self.payout_iban.is_empty() {
            self.payout_iban = env.get(&variable(&name, "PAYOUT_IBAN")).unwrap_or_default();
        }

        payer_checks(
            &mut self.payer_checks,
            env,
            &name,
            &[PayerCheck::NationalCode, PayerCheck::Cards],
        )
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "amount": order.amount,
            "currency": "IRR",
            "callbackUrl": order.callback_url,
            "clientReferenceNumber": order.id,
        });
        let optional = [
            ("payerMobileNumber", order.mobile()),
            ("description", &order.description),
        ];
        let mut body = fields(body, &optional, &order.extra);
        // Only what is on, because Jibit says nothing about the others.
        for check in self.info().enforces(&order.payer) {
            if check == PayerCheck::NationalCode {
                body["payerNationalCode"] = json!(order.payer.national_code);
            } else {
                body["payerCardNumbers"] = json!(order.payer.cards);
            }
        }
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
        let state = purchase.text(["state"]);
        let taken = state == "SUCCESS" || state == "MANUALLY_SUCCESS";
        same_amount(purchase.int(["amount"]), payment, taken)?;
        payment.tracking_code = or(purchase.text(["pspRrn"]), || {
            or(purchase.text(["pspRRN"]), || sent("pspRRN"))
        });
        payment.card = or(purchase.text(["pspMaskedCardNumber"]), || sent("payerMaskedCardNumber"));
        payment.card_hash = purchase.text(["pspHashedCardNumber"]);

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
        refund.tracking_code = res.text(["transferId"]);
        if refund.tracking_code.is_empty() {
            return Err(Error::new(Code::UnknownResult, "", "the answer has no transferId"));
        }
        refund.status = Status::RefundPending;

        Ok(())
    }

    /// Jibit doesn't take the refund's own id, so when the answer to a part of a payment was lost
    /// and there is another refund of the same amount, a person must look in Jibit's panel.
    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let url = format!("{BASE}purchases/refunds/{}", encode(&payment.token));
        let res = self.send(client, Request::get(url)).await?;
        if !res.has(["transfers"]) {
            return Err(Error::new(Code::UnknownError, "", "the answer has no transfers"));
        }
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

    async fn account_of(&self, client: &Client, card_or_iban: &str) -> Result<Account> {
        let res = if card_or_iban.starts_with("IR") {
            self.inquire(client, "ibans", &[("value", card_or_iban)]).await?
        } else {
            self.inquire(client, "cards", &[("iban", "true"), ("number", card_or_iban)])
                .await?
        };
        let info = res.at(["ibanInfo"]);

        Ok(Account {
            iban: info.text(["iban"]),
            bank: info.text(["bank"]),
            number: info.text(["depositNumber"]),
            owners: info.list(["owners"]).iter().map(owner).collect(),
            state: match info.text(["status"]).as_str() {
                "ACTIVE" => Some(AccountState::Active),
                "BLOCK_WITH_DEPOSIT" | "BLOCK_WITHOUT_DEPOSIT" => Some(AccountState::Blocked),
                "IDLE" => Some(AccountState::Idle),
                _ => None,
            },
            ..Account::default()
        })
    }

    /// A national code with a mobile number (Shahkar), a card, an IBAN, or a name and birth date,
    /// a card or an IBAN with a name, and a company with a mobile number or an IBAN.
    async fn match_person(&self, client: &Client, person: &Person) -> Result<Matching> {
        let given = person.given();
        let names = given == "national_code,birth_date,first_name,last_name";
        let mut full_name = String::new();
        match given.as_str() {
            "card,first_name,last_name" | "iban,first_name,last_name" => {
                full_name = format!("{} {}", person.first_name, person.last_name);
            }
            "national_code,mobile"
            | "national_code,card"
            | "national_code,iban"
            | "national_code,card,birth_date"
            | "national_code,iban,birth_date"
            | "mobile,company_id"
            | "iban,company_id" => {}
            _ if names => {}
            _ => {
                let message = format!("Jibit can't compare {given}");
                return Err(Error::new(Code::Unsupported, "", message));
            }
        }
        let query = [
            ("birthDate", &*person.birth_date),
            ("cardNumber", &person.card),
            ("firstName", if names { &person.first_name } else { "" }),
            ("iban", &person.iban),
            ("lastName", if names { &person.last_name } else { "" }),
            ("legalNationalCode", &person.company_id),
            ("mobileNumber", &person.mobile),
            ("name", &full_name),
            ("nationalCode", &person.national_code),
        ];
        if !names {
            let res = self.inquire(client, "services/matching", &query).await?;
            return Ok(Matching::new(res.is_true(["matched"])));
        }
        let res = self.inquire(client, "services/identity/similarity", &query).await?;
        let first = res.int(["firstNameSimilarityPercentage"]);

        Ok(Matching::names(first.min(res.int(["lastNameSimilarityPercentage"]))))
    }

    async fn identity_of(&self, client: &Client, national_code: &str, birth_date: &str) -> Result<Identity> {
        let query = [("birthDate", birth_date), ("nationalCode", national_code)];
        let info = self
            .inquire(client, "services/identity", &query)
            .await?
            .at(["identityInfo"]);

        Ok(Identity {
            first_name: info.text(["firstName"]),
            last_name: info.text(["lastName"]),
            father_name: info.text(["fatherName"]),
            gender: gender(&info),
            alive: info.is_true(["alive"]),
        })
    }

    async fn address_of(&self, client: &Client, postal_code: &str) -> Result<Address> {
        let res = self
            .inquire(client, "services/postal", &[("code", postal_code)])
            .await?;
        let info = res.at(["addressInfo"]);

        Ok(Address {
            province: info.text(["province"]),
            city: info.text(["city"]),
            text: info.text(["address"]),
        })
    }

    async fn foreigner_of(&self, client: &Client, fida: &str) -> Result<Foreigner> {
        let res = self
            .inquire(client, "services/foreigners/identity", &[("fida", fida)])
            .await?;
        let info = res.at(["foreignerIdentityInfo"]);

        Ok(Foreigner {
            first_name: info.text(["firstName"]),
            last_name: info.text(["lastName"]),
            father_name: info.text(["fatherName"]),
            birth_date: info.text(["birthDate"]),
            gender: gender(&info),
            nationality: info.text(["nationality"]),
            province: info.text(["provinceName"]),
        })
    }

    async fn company_of(&self, client: &Client, national_id: &str) -> Result<Company> {
        let res = self
            .inquire(client, "services/identity/legal", &[("nationalCode", national_id)])
            .await?;
        let info = res.at(["legalIdentityInfo"]);

        Ok(Company {
            national_id: info.text(["nationalCode"]),
            name: info.text(["name"]),
            kind: info.text(["companyTypeDescription"]),
            register_number: info.text(["registerNumber"]),
            register_date: info.text(["registerDate"]),
            postal_code: info.text(["postalCode"]),
            address: info.text(["address"]),
        })
    }

    /// Jibit takes a fee for the board and one for the signers.
    async fn signers_of(&self, client: &Client, national_id: &str) -> Result<Signers> {
        let query = [
            ("members", "true"),
            ("nationalCode", national_id),
            ("signHolders", "true"),
        ];
        let res = self.inquire(client, "services/identity/legal", &query).await?;
        let info = res.at(["legalIdentityInfo"]);
        let member = |member: &Body| Member {
            name: or(member.text(["name"]), || owner(member)),
            national_code: member.text(["nationalCode"]),
            position: member.text(["position"]),
            start_date: member.text(["startDate"]),
            end_date: member.text(["endDate"]),
        };

        Ok(Signers {
            rule: info.text(["signatureInfo"]),
            members: info.list(["members"]).iter().map(member).collect(),
        })
    }

    /// The reason can be one of Jibit's names, such as `KHARID_KALA`.
    async fn send_payout(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        let body = json!({
            "recordTrackId": uuid(&payout.id),
            "destinationIban": payout.iban,
            "amount": payout.amount,
        });
        let optional = [
            ("sourceIban", &*self.payout_iban),
            ("transferReason", &payout.reason),
            ("requestDescription", &payout.description),
        ];
        let body = fields(body, &optional, &payout.extra);
        let request = Request::post(format!("{PAYOUT}orders/settlement")).json(body);

        settled(payout, &self.pay(client, request).await?)
    }

    async fn payout_status(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        let request = Request::get(format!("{PAYOUT}orders/settlement/{}", uuid(&payout.id)));

        settled(payout, &self.pay(client, request).await?)
    }

    /// What is left in the account of `payout_iban`.
    async fn balance(&self, client: &Client) -> Result<Money> {
        if self.payout_iban.is_empty() {
            let message = "this needs Jibit's payout_iban";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        let url = format!("{PAYOUT}orders/balance/{}/aug-balance", encode(&self.payout_iban));
        let res = self.pay(client, Request::get(url)).await?;

        Ok(Money::rial(res.int(["realBalance", "remainingBalance"])))
    }
}

fn gender(info: &Body) -> String {
    match info.text(["gender"]).as_str() {
        "MALE" => "male",
        "FEMALE" => "female",
        _ => "",
    }
    .to_owned()
}

const BASE: &str = "https://napi.jibit.ir/ppg/v3/";
const INQUIRY: &str = "https://napi.jibit.ir/ide/v1/";
const PAYOUT: &str = "https://napi.jibit.ir/cobank/v1/";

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
            login: || {
                login(
                    client,
                    format!("{BASE}tokens"),
                    &self.api_key,
                    &self.secret_key,
                    failure,
                )
            },
        };
        let res = access.send(client, request).await?;

        if res.ok() { Ok(res) } else { Err(failure(&res)) }
    }

    /// Asks the inquiry service. What is empty is not sent.
    async fn inquire(&self, client: &Client, service: &str, query: &[(&str, &str)]) -> Result<Response> {
        let query: Vec<_> = query
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| format!("{name}={}", encode(value)))
            .collect();
        let request = Request::get(format!("{INQUIRY}{service}?{}", query.join("&")));

        product(
            client,
            INQUIRY,
            &self.inquiry_api_key,
            &self.inquiry_secret_key,
            request,
        )
        .await
    }

    async fn pay(&self, client: &Client, request: Request) -> Result<Response> {
        product(client, PAYOUT, &self.payout_api_key, &self.payout_secret_key, request).await
    }
}

/// Sends a request to one of the products that have their own keys.
async fn product(client: &Client, base: &str, api_key: &str, secret_key: &str, request: Request) -> Result<Response> {
    if api_key.is_empty() {
        let message = format!("the settings have no keys for {base}");
        return Err(Error::new(Code::Unsupported, "", message));
    }
    let access = Access {
        account: &[base, api_key],
        login: || {
            login(
                client,
                format!("{base}tokens/generate"),
                api_key,
                secret_key,
                product_failure,
            )
        },
    };
    let res = access.send(client, request).await?;

    if res.ok() { Ok(res) } else { Err(product_failure(&res)) }
}

async fn login(
    client: &Client,
    url: String,
    api_key: &str,
    secret_key: &str,
    failure: fn(&Response) -> Error,
) -> Result<(String, i64)> {
    let body = json!({ "apiKey": api_key, "secretKey": secret_key });
    let res = client.send(Request::post(url).json(body)).await?;
    let token = res.text(["accessToken"]);

    if token.is_empty() {
        Err(failure(&res))
    } else {
        Ok((token, 86_400))
    }
}

fn settled(payout: &mut Payout, res: &Response) -> Result<()> {
    let mut records = res.list(["records"]);
    records.retain(|record| record.text(["recordType"]) != "ARCHIVE"); // another record took its place
    let references = joined(records.iter().map(|record| record.text(["bankReferenceNumber"])));
    payout.tracking_code = or(res.text(["referenceNumber"]), || payout.tracking_code.clone());
    payout.reference = or(references, || payout.reference.clone());
    let parts: Vec<_> = records
        .iter()
        .map(|record| match record.text(["state"]).as_str() {
            "RECEIVED"
            | "WAITING_FOR_FEE"
            | "WAITING_FOR_BALANCE"
            | "SOURCE_PROCESSING"
            | "DESTINATION_PROCESSING"
            | "WAITING_FOR_AUTO_RENEW" => Status::Pending,
            "TRANSFERRED" => Status::Paid,
            "CANCELLED" => Status::Canceled,
            "FAILED" | "TRANSFERRED_REVERTED" => Status::Failed,
            _ => Status::Unknown,
        })
        .collect();
    payout.status = together(&parts)?;

    Ok(())
}

/// The code of an inquiry's error. Jibit has one for each field, such as `nationalCode.not_valid`.
fn inquiry_code(bank_code: &str) -> Option<Code> {
    let (field, problem) = bank_code.split_once('.').unwrap_or((bank_code, ""));
    Some(match (bank_code, problem) {
        ("invalid.credentials", _) => Code::InvalidCredentials,
        ("invalid.request_body" | "parameters.not_acceptable", _) => Code::InvalidRequest,
        ("forbidden" | "daily_limit.reached", _) => Code::NotAllowed,
        ("handler.too_many_requests", _) => Code::TooManyRequests,
        ("handler.not_found" | "handler.not_implemented" | "card_type.not_supported", _) => Code::Unsupported,
        ("providers.not_available" | "conversion.failed" | "server.error", _) => Code::GatewayError,
        (_, "not_valid" | "is_required" | "length_exceeded" | "not_provided" | "too_many") => Code::InvalidRequest,
        (_, "not_found" | "owner_not_found") => Code::NotFound,
        (_, "black_listed") => Code::NotAllowed,
        _ if field == "card" && !problem.is_empty() => Code::InvalidState, // it is lost, expired, or stopped
        _ => return None,
    })
}

fn product_failure(res: &Response) -> Error {
    let error = res
        .list(["errors"])
        .into_iter()
        .next()
        .unwrap_or_else(|| res.body.clone());
    let bank_code = error.text(["code"]);

    res.failure(
        inquiry_code(&bank_code).or_else(|| code(&bank_code)),
        bank_code,
        error.text(["message"]),
    )
}

/// The id that Jibit takes: the payout's own when it is a UUID, or one that is always the same for
/// it.
fn uuid(id: &str) -> String {
    let parts: Vec<_> = id.split('-').collect();
    let lengths: Vec<_> = parts.iter().map(|part| part.len()).collect();
    let digits = |part: &&str| {
        part.bytes()
            .all(|digit| digit.is_ascii_digit() || (b'a'..=b'f').contains(&digit))
    };
    if lengths == [8, 4, 4, 4, 12] && parts.iter().all(digits) {
        return id.to_owned();
    }
    let mut hash = Sha256::digest(id);
    hash[6] = hash[6] & 0x0f | 0x80;
    hash[8] = hash[8] & 0x3f | 0x80;
    let hex = hex(&hash);

    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn failure(res: &Response) -> Error {
    let error = res.list(["errors"]).into_iter().next().unwrap_or_default();
    let bank_code = error.text(["code"]);

    res.failure(code(&bank_code), bank_code, error.text(["message"]))
}
