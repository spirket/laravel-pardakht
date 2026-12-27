use std::time::SystemTime;

use async_trait::async_trait;
use laravel::config::Env;
use serde::Serialize;

use crate::{
    Account, Address, Callback, Client, Code, Company, Error, Foreigner, Identity, Matching, Money, Order, PayerCheck,
    Payment, Payout, Person, Photos, Refund, Result, Signers,
};

/// A bank or service that takes payments. Only `info`, `start`, and `verify` are required; what a
/// gateway doesn't have fails with [`Code::Unsupported`] before anything is sent.
///
/// A gateway only talks to its bank, and writes what it learns on the payment. Locks, logs, events,
/// and statuses after an error are the same for all.
///
/// The functions of the crate with the same names tell more about each method.
#[async_trait]
#[allow(unused_variables)]
pub trait Gateway: Send + Sync + 'static {
    /// The gateway's name and limits.
    fn info(&self) -> Info;

    /// Reads the settings that the application didn't give in code. [`setting`](crate::setting)
    /// does it for one field.
    ///
    /// # Errors
    ///
    /// Returns why the application must not start.
    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        Ok(())
    }

    /// Registers the payment, and sets its token and where the customer pays.
    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()>;

    /// Asks for the money. The callback is `None` when the customer never came back.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()>;

    /// Finishes a verified payment.
    async fn settle(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        unsupported()
    }

    /// Undoes a whole payment.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        unsupported()
    }

    /// Gives back all or a part of a payment.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        unsupported()
    }

    /// Asks where a refund stands.
    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        unsupported()
    }

    /// Tells that the customer has the goods.
    async fn deliver(&self, client: &Client, payment: &Payment, delivery: &Delivery) -> Result<()> {
        unsupported()
    }

    /// Lowers a payment to a new order.
    async fn update(&self, client: &Client, payment: &mut Payment, order: &Order) -> Result<()> {
        unsupported()
    }

    /// Asks where a payment stands.
    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        unsupported()
    }

    /// Finds the account of a card or an IBAN.
    async fn account_of(&self, client: &Client, card_or_iban: &str) -> Result<Account> {
        unsupported()
    }

    /// Asks whether what a person has belongs to one person.
    async fn match_person(&self, client: &Client, person: &Person) -> Result<Matching> {
        unsupported()
    }

    /// Finds who has a national code. The birth date has only digits, such as 13700131.
    async fn identity_of(&self, client: &Client, national_code: &str, birth_date: &str) -> Result<Identity> {
        unsupported()
    }

    /// Finds the address of a postal code.
    async fn address_of(&self, client: &Client, postal_code: &str) -> Result<Address> {
        unsupported()
    }

    /// Finds the photos of who has a national code. The birth date has only digits.
    async fn photos_of(&self, client: &Client, national_code: &str, birth_date: &str) -> Result<Photos> {
        unsupported()
    }

    /// Finds who has a FIDA code.
    async fn foreigner_of(&self, client: &Client, fida: &str) -> Result<Foreigner> {
        unsupported()
    }

    /// Finds the company of a national ID.
    async fn company_of(&self, client: &Client, national_id: &str) -> Result<Company> {
        unsupported()
    }

    /// Finds who signs for a company, and its board.
    async fn signers_of(&self, client: &Client, national_id: &str) -> Result<Signers> {
        unsupported()
    }

    /// The money that payouts can use.
    async fn balance(&self, client: &Client) -> Result<Money> {
        unsupported()
    }

    /// Sends money to an IBAN.
    async fn send_payout(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        unsupported()
    }

    /// Asks where a payout stands.
    async fn payout_status(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        unsupported()
    }

    /// Takes back a payout.
    async fn cancel_payout(&self, client: &Client, payout: &mut Payout) -> Result<()> {
        unsupported()
    }

    /// Whether [`eligible`](Self::eligible) asks the service.
    fn asks_eligibility(&self) -> bool {
        false
    }

    /// Asks whether the service takes an amount.
    async fn eligible(&self, client: &Client, amount: Money) -> Result<Eligibility> {
        unsupported()
    }
}

fn unsupported<T>() -> Result<T> {
    Err(Error::new(Code::Unsupported, "", ""))
}

/// What sort of service a gateway is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Kind {
    Bank,
    Facilitator,
    PayLater,
    /// A company of which the application has settings for other services, but none for payments.
    Services,
}

/// What a checkout page shows of a gateway.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Info {
    /// Its name, for [`Order::gateway`].
    pub name: String,
    /// Its name in Persian.
    pub title: &'static str,
    /// What sort of service it is.
    pub kind: Kind,
    /// The least amount that it takes, when its documentation tells one.
    pub min: Option<Money>,
    /// The most that it takes, when its documentation tells it.
    pub max: Option<Money>,
    /// It counts in tomans, so it can't take an amount whose rials don't end in a zero.
    pub toman: bool,
    /// What the gateway really enforces of an order's [`Payer`](crate::Payer).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub payer_checks: Vec<PayerCheck>,
    /// [`verify`](crate::verify) brings the SHA-256 of the card's number, so allowed cards are
    /// always compared.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hashes_cards: bool,
    /// The service's words for the customer, such as the installments. Only
    /// [`available`](crate::available) has it.
    pub note: Option<Eligibility>,
}

impl Info {
    /// A gateway without limits. `fallback` is its name when `name` is empty.
    pub fn new(name: &str, fallback: &str, title: &'static str, kind: Kind) -> Self {
        Self {
            name: if name.is_empty() { fallback } else { name }.to_owned(),
            title,
            kind,
            min: None,
            max: None,
            toman: false,
            payer_checks: Vec::new(),
            hashes_cards: false,
            note: None,
        }
    }

    /// Whether the amount is within the limits.
    pub fn takes(&self, amount: Money) -> bool {
        self.kind != Kind::Services
            && !(self.toman && amount.rials() % 10 != 0)
            && self.min.is_none_or(|min| amount >= min)
            && self.max.is_none_or(|max| amount <= max)
    }
}

/// Whether a service takes an amount, and its words about it for the customer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Eligibility {
    /// Whether it takes the amount.
    pub eligible: bool,
    /// A short text, such as the number of installments.
    pub title: String,
    /// A longer one.
    pub description: String,
}

/// What the shop sent to the customer.
#[derive(Clone, Debug)]
pub struct Delivery {
    /// The number of the invoice.
    pub invoice: String,
    /// When it was sent.
    pub at: SystemTime,
    /// The names of the products.
    pub products: Vec<String>,
}
