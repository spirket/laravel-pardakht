use std::sync::LazyLock;
use std::time::Instant;

use laravel::event::Event;
use laravel::task;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tracing::Instrument;

use crate::accounts::Opened;
use crate::client::{key, millis, quietly};
use crate::run::{Ended, Pardakht, locked, report, standard};
use crate::{Client, Code, Error, Gateway, Money, Operation, Result, Status, once};

/// A bank account.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    /// The IBAN.
    pub iban: String,
    /// The bank's part of the IBAN, such as 012. It is the same whatever the gateway is.
    pub bank_code: String,
    /// The bank as the gateway names it.
    pub bank: String,
    /// The number at the bank.
    pub number: String,
    /// The names of the owners.
    pub owners: Vec<String>,
    /// Whether it takes money, when the gateway tells it.
    pub state: Option<AccountState>,
}

/// Whether an account takes money.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum AccountState {
    Active,
    Blocked,
    Idle,
}

/// What [`match_person`] compares. Set only what must belong together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    /// The national code.
    pub national_code: String,
    /// The mobile number: 09123456789.
    pub mobile: String,
    /// A card's number.
    pub card: String,
    /// An IBAN.
    pub iban: String,
    /// The birth date in the Iranian calendar: 1370-01-31.
    pub birth_date: String,
    /// The first name.
    pub first_name: String,
    /// The last name.
    pub last_name: String,
    /// The national ID of a company, which has 11 digits.
    pub company_id: String,
}

impl Person {
    /// The names of the fields that are set, in the order of the struct, such as
    /// `national_code,mobile`. A gateway chooses its service by it.
    pub fn given(&self) -> String {
        let fields = [
            ("national_code", &self.national_code),
            ("mobile", &self.mobile),
            ("card", &self.card),
            ("iban", &self.iban),
            ("birth_date", &self.birth_date),
            ("first_name", &self.first_name),
            ("last_name", &self.last_name),
            ("company_id", &self.company_id),
        ];
        let given: Vec<_> = fields
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, _)| *name)
            .collect();

        given.join(",")
    }
}

/// The answer of [`match_person`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Matching {
    /// Whether all of it belongs to one person.
    pub matched: bool,
    /// How much the names are like the registered ones, from 0 to 100, when a name was compared.
    pub similarity: i64,
}

impl Matching {
    /// The answer of a gateway that compares numbers.
    pub const fn new(matched: bool) -> Self {
        Self { matched, similarity: 0 }
    }

    /// The answer for names, which match from 80.
    pub const fn names(similarity: i64) -> Self {
        Self {
            matched: similarity >= 80,
            similarity,
        }
    }
}

/// Who the civil registry has under a national code.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Identity {
    /// The first name.
    pub first_name: String,
    /// The last name.
    pub last_name: String,
    /// The father's name.
    pub father_name: String,
    /// `male`, `female`, or empty.
    pub gender: String,
    /// Whether the registry says that the person lives.
    pub alive: bool,
}

/// The photos of a person as data URLs, such as `data:image/jpeg;base64,...`. One that the registry
/// doesn't have is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Photos {
    /// Of the national card.
    pub card: String,
    /// Of the birth certificate.
    pub certificate: String,
}

/// Who has a FIDA code, the number of foreigners in Iran.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Foreigner {
    /// The first name.
    pub first_name: String,
    /// The last name.
    pub last_name: String,
    /// The father's name.
    pub father_name: String,
    /// The birth date, as the gateway writes it.
    pub birth_date: String,
    /// `male`, `female`, or empty.
    pub gender: String,
    /// The nationality.
    pub nationality: String,
    /// The province.
    pub province: String,
}

/// What the companies' registry has under a national ID.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Company {
    /// The national ID.
    pub national_id: String,
    /// The name.
    pub name: String,
    /// The type.
    #[serde(rename = "type")]
    pub kind: String,
    /// The number in the registry.
    pub register_number: String,
    /// When it was registered, as the gateway writes it.
    pub register_date: String,
    /// The postal code.
    pub postal_code: String,
    /// The address.
    pub address: String,
}

/// Whose signatures bind a company.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Signers {
    /// The text of the registry, such as "two of the board's members".
    pub rule: String,
    /// The board.
    pub members: Vec<Member>,
}

/// One of a company's board. The dates are as the gateway writes them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Member {
    /// The name.
    pub name: String,
    /// The national code, or empty when the gateway doesn't tell it.
    pub national_code: String,
    /// What they do.
    pub position: String,
    /// Since when.
    pub start_date: String,
    /// Until when, which can be over.
    pub end_date: String,
}

/// Where a postal code is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Address {
    /// The province.
    pub province: String,
    /// The city or village.
    pub city: String,
    /// The rest.
    pub text: String,
}

/// Money from the shop's account to someone's IBAN. Save it before you send it and after each
/// change, like a [`Payment`](crate::Payment).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Payout {
    /// The application's own id of the payout. Never use one twice, also not after a payout that
    /// failed.
    pub id: String,
    /// The name of the gateway that sends it.
    pub gateway: String,
    /// How much it is.
    pub amount: Money,
    /// Where it goes.
    pub iban: String,
    /// The gateway's code for what the money is for. Vandar needs one.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// What the receiver sees, where the bank shows it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Fields that only one gateway knows. They are not saved.
    #[serde(skip)]
    pub extra: Map<String, Value>,
    /// Where it stands.
    pub status: Status,
    /// The gateway's number for it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub tracking_code: String,
    /// The bank's number, which the receiver can follow.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reference: String,
}

/// The event that tells the application's listeners that an operation of a payout ended, well or
/// not. Payouts are not in the package's tables.
#[derive(Clone, Debug, Event)]
pub struct PayoutFinished {
    /// What was asked.
    pub operation: Operation,
    /// The payout as it stands now.
    pub payout: Payout,
    /// Why it failed, or `None` when it went well.
    pub error: Option<Error>,
    /// How long it took.
    pub duration_ms: u64,
}

fn pattern(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern should be valid")
}

static IBAN: LazyLock<Regex> = LazyLock::new(|| pattern("^IR[0-9]{24}$"));
static CARD: LazyLock<Regex> = LazyLock::new(|| pattern("^[0-9]{16}$"));
static TEN: LazyLock<Regex> = LazyLock::new(|| pattern("^[0-9]{10}$"));
static FIDA: LazyLock<Regex> = LazyLock::new(|| pattern("^[0-9]{6,16}$"));
static COMPANY: LazyLock<Regex> = LazyLock::new(|| pattern("^[0-9]{11}$"));
static DATE: LazyLock<Regex> = LazyLock::new(|| pattern("^1[34][0-9]{6}$"));

/// A card, an IBAN, or a date without what people write between the digits.
fn compact(number: &str) -> String {
    number.replace([' ', '-', '/'], "").to_uppercase()
}

/// Finds the account of a card or an IBAN, and whose it is. The company takes a fee for each
/// inquiry, also when it finds nothing.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn account_of(gateway: &str, card_or_iban: &str) -> Result<Account> {
    let pardakht = Pardakht::resolve().await?;
    let number = compact(card_or_iban);
    let found = pardakht.find(Operation::Account, gateway, Money::default());

    inquire(Operation::Account, gateway, &found, async {
        let service = at(&found)?;
        valid(IBAN.is_match(&number) || CARD.is_match(&number))?;
        let mut account = service.account_of(&pardakht.client, &number).await?;
        account.bank_code = account.iban.get(4..7).unwrap_or_default().to_owned();

        Ok(account)
    })
    .await
}

/// Asks whether what a person has belongs to one person: a national code and the owner of a mobile
/// number, a card, or an IBAN, or a name. A company has a national ID in the place of the code. A
/// gateway has only some of these pairs, and the others are [`Code::Unsupported`].
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn match_person(gateway: &str, mut person: Person) -> Result<Matching> {
    let pardakht = Pardakht::resolve().await?;
    for number in [&mut person.card, &mut person.iban, &mut person.birth_date] {
        *number = compact(number);
    }
    let found = pardakht.find(Operation::Match, gateway, Money::default());

    inquire(Operation::Match, gateway, &found, async {
        let service = at(&found)?;
        let right = |value: &str, form: &Regex| value.is_empty() || form.is_match(value);
        valid(
            right(&person.national_code, &TEN)
                && right(&person.card, &CARD)
                && right(&person.iban, &IBAN)
                && right(&person.birth_date, &DATE)
                && right(&person.company_id, &COMPANY),
        )?;

        service.match_person(&pardakht.client, &person).await
    })
    .await
}

/// Finds who has a national code and a birth date, which is in the Iranian calendar: 1370-01-31.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn identity_of(gateway: &str, national_code: &str, birth_date: &str) -> Result<Identity> {
    let pardakht = Pardakht::resolve().await?;
    let birth_date = compact(birth_date);
    let found = pardakht.find(Operation::Identity, gateway, Money::default());

    inquire(Operation::Identity, gateway, &found, async {
        let service = at(&found)?;
        valid(TEN.is_match(national_code) && DATE.is_match(&birth_date))?;

        service.identity_of(&pardakht.client, national_code, &birth_date).await
    })
    .await
}

/// Finds the address of a postal code.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn address_of(gateway: &str, postal_code: &str) -> Result<Address> {
    let pardakht = Pardakht::resolve().await?;
    let postal_code = compact(postal_code);
    let found = pardakht.find(Operation::Address, gateway, Money::default());

    inquire(Operation::Address, gateway, &found, async {
        let service = at(&found)?;
        valid(TEN.is_match(&postal_code))?;

        service.address_of(&pardakht.client, &postal_code).await
    })
    .await
}

/// Finds the photos of who has a national code and a birth date. It is [`Code::NotFound`] when the
/// registry has none.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn photos_of(gateway: &str, national_code: &str, birth_date: &str) -> Result<Photos> {
    let pardakht = Pardakht::resolve().await?;
    let birth_date = compact(birth_date);
    let found = pardakht.find(Operation::Photos, gateway, Money::default());

    inquire(Operation::Photos, gateway, &found, async {
        let service = at(&found)?;
        valid(TEN.is_match(national_code) && DATE.is_match(&birth_date))?;

        service.photos_of(&pardakht.client, national_code, &birth_date).await
    })
    .await
}

/// Finds who has a FIDA code, the number of foreigners in Iran.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn foreigner_of(gateway: &str, fida: &str) -> Result<Foreigner> {
    let pardakht = Pardakht::resolve().await?;
    let fida = compact(fida);
    let found = pardakht.find(Operation::Foreigner, gateway, Money::default());

    inquire(Operation::Foreigner, gateway, &found, async {
        let service = at(&found)?;
        valid(FIDA.is_match(&fida))?;

        service.foreigner_of(&pardakht.client, &fida).await
    })
    .await
}

/// Finds the company of a national ID, which has 11 digits.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn company_of(gateway: &str, national_id: &str) -> Result<Company> {
    let pardakht = Pardakht::resolve().await?;
    let found = pardakht.find(Operation::Company, gateway, Money::default());

    inquire(Operation::Company, gateway, &found, async {
        let service = at(&found)?;
        valid(COMPANY.is_match(national_id))?;

        service.company_of(&pardakht.client, national_id).await
    })
    .await
}

/// Finds who signs for a company, and its board. A member's time can be over, so look at
/// [`Member::end_date`].
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn signers_of(gateway: &str, national_id: &str) -> Result<Signers> {
    let pardakht = Pardakht::resolve().await?;
    let found = pardakht.find(Operation::Signers, gateway, Money::default());

    inquire(Operation::Signers, gateway, &found, async {
        let service = at(&found)?;
        valid(COMPANY.is_match(national_id))?;

        service.signers_of(&pardakht.client, national_id).await
    })
    .await
}

/// The money that payouts can use.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn balance_of(gateway: &str) -> Result<Money> {
    let pardakht = Pardakht::resolve().await?;
    let found = pardakht.find(Operation::Balance, gateway, Money::default());

    inquire(Operation::Balance, gateway, &found, async {
        let service = at(&found)?;
        service.balance(&pardakht.client).await
    })
    .await
}

fn valid(valid: bool) -> Result<()> {
    if valid {
        return Ok(());
    }

    Err(Error::new(
        Code::InvalidRequest,
        "",
        "a number or date doesn't have the right form",
    ))
}

fn at(found: &Result<Opened>) -> Result<&dyn Gateway> {
    found.as_ref().map_err(Clone::clone)?.gateway()
}

/// Asks a gateway something that no payment has a part in. It is logged without what was asked and
/// answered, because that tells who a person is.
async fn inquire<T>(
    operation: Operation,
    gateway: &str,
    found: &Result<Opened>,
    ask: impl Future<Output = Result<T>>,
) -> Result<T> {
    let gateway = found.as_ref().map_or(gateway, |one| &one.info.name);
    let span = tracing::info_span!("pardakht", gateway, operation = operation.as_str());
    async {
        let started = Instant::now();
        let result = ask.await.map_err(|error| standard(error, operation, gateway));
        report(
            operation,
            result.as_ref().err(),
            Ended {
                duration_ms: millis(started),
                ..Ended::default()
            },
        );

        result
    }
    .instrument(span)
    .await
}

/// Sends money to an IBAN. Banks move it in cycles, so it stays [`Status::Pending`] until
/// [`payout_status`] says otherwise.
///
/// A payout is sent only once. When its answer was lost it is [`Status::Unknown`]: ask
/// `payout_status`, and send a payout with a new id only after that one says [`Status::Failed`] or
/// [`Status::Canceled`]. A repeat with the same id gets the answer of the first.
///
/// # Errors
///
/// Returns why it wasn't sent, with the payout as it stands now.
pub async fn send_payout(mut payout: Payout) -> Result<Payout> {
    payout.iban = compact(&payout.iban);

    run(Operation::Payout, payout).await
}

/// Asks where a payout stands. A bank can also send a paid one back, for example when the account
/// is closed, and then it is failed.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn payout_status(payout: &Payout) -> Result<Payout> {
    run(Operation::PayoutStatus, payout.clone()).await
}

/// Takes back a payout that the bank didn't start yet.
///
/// # Errors
///
/// Returns why it isn't taken back.
pub async fn cancel_payout(payout: &Payout) -> Result<Payout> {
    run(Operation::CancelPayout, payout.clone()).await
}

async fn run(operation: Operation, mut payout: Payout) -> Result<Payout> {
    let pardakht = Pardakht::resolve().await?;
    let found = pardakht.find(operation, &payout.gateway, payout.amount);
    if let Ok(one) = &found {
        payout.gateway.clone_from(&one.info.name);
    }
    let span = tracing::info_span!(
        "pardakht",
        payout_id = payout.id,
        gateway = payout.gateway,
        operation = operation.as_str()
    );
    let mut before = payout.clone();
    let work = finish(pardakht.client, found, operation, payout).instrument(span);
    if !operation.changes() {
        return work.await;
    }

    // A customer who closes the browser must not stop a request that moves money.
    match task::spawn(work).await {
        Ok(result) => result,
        Err(panicked) => Err(failed(
            Error::caused(Code::UnknownError, panicked),
            operation,
            &mut before,
        )),
    }
}

async fn finish(client: Client, found: Result<Opened>, operation: Operation, mut payout: Payout) -> Result<Payout> {
    let started = Instant::now();
    let error = work(&client, found, operation, &mut payout)
        .await
        .err()
        .map(|error| failed(error, operation, &mut payout));
    let duration_ms = millis(started);
    report(
        operation,
        error.as_ref(),
        Ended {
            amount: Some(payout.amount.rials()),
            status: Some(payout.status.as_str()),
            tracking_code: Some(&payout.tracking_code),
            duration_ms,
            ..Ended::default()
        },
    );
    let event = PayoutFinished {
        operation,
        payout: payout.clone(),
        error: error.clone(),
        duration_ms,
    };
    quietly("a listener failed", event.dispatch().await);

    error.map_or(Ok(payout), Err)
}

async fn work(client: &Client, found: Result<Opened>, operation: Operation, payout: &mut Payout) -> Result<()> {
    let found = found?;
    let gateway = found.gateway()?;
    match operation {
        Operation::PayoutStatus => return gateway.payout_status(client, payout).await,
        Operation::CancelPayout => return gateway.cancel_payout(client, payout).await,
        _ => {}
    }
    if payout.status != Status::Pending || !payout.tracking_code.is_empty() {
        let mut error = Error::new(Code::InvalidState, "", "the payout was sent before");
        error.status = Some(payout.status);
        return Err(error);
    }
    if payout.id.is_empty() || payout.amount.rials() <= 0 || !IBAN.is_match(&payout.iban) {
        return Err(Error::new(
            Code::InvalidRequest,
            "",
            "the payout needs an id, an amount, and an IBAN",
        ));
    }

    let key = key(&["payout", &payout.gateway, &payout.id]);
    let lock = format!("{key}:lock");
    locked(client, &lock, async {
        if let Some(before) = once::recall::<Payout>(&key).await {
            let same = before.sent.amount == payout.amount && before.sent.iban == payout.iban;
            return before.repeat(same, payout);
        }
        once::remember(&key, payout, false).await;
        let result = gateway.send_payout(client, payout).await;
        once::ended(&key, payout, &result).await;

        result
    })
    .await
}

/// The error with the status that the payout has after it.
fn failed(error: Error, operation: Operation, payout: &mut Payout) -> Error {
    let mut error = standard(error, operation, &payout.gateway);
    payout.status = error.status.unwrap_or(match (operation, error.code) {
        (Operation::Payout, Code::DuplicateOrder) => Status::Unknown,
        (Operation::Payout | Operation::CancelPayout, code) if code.uncertain() => Status::Unknown,
        (Operation::Payout, Code::InProgress) => payout.status,
        (Operation::Payout, _) | (Operation::PayoutStatus, Code::NotFound) => Status::Failed,
        _ => payout.status,
    });
    error.status = Some(payout.status);
    error.payout = Some(Box::new(payout.clone()));

    error
}
