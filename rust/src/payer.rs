use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Info, Payment};

/// Who must pay, when that matters: the owner of a national code or of a mobile number, or anyone
/// with one of the allowed cards. Each gateway gets what it has a field for, and [`Info`] tells
/// what it really enforces.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Payer {
    /// The national code, with 10 digits.
    pub national_code: String,
    /// The mobile number, such as 09123456789.
    pub mobile: String,
    /// The whole numbers of the cards that may pay.
    pub cards: Vec<String>,
}

/// What a gateway can make sure of before it takes the money.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayerCheck {
    /// The card is of the person with this national code.
    NationalCode,
    /// The card is of the owner of this mobile number.
    Mobile,
    /// Only one card can pay. With more allowed cards, the gateway isn't told.
    Card,
    /// Only the allowed cards can pay, however many.
    Cards,
}

impl PayerCheck {
    /// The check as JSON and settings have it, such as `national_code`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NationalCode => "national_code",
            Self::Mobile => "mobile",
            Self::Card => "card",
            Self::Cards => "cards",
        }
    }
}

/// Whether the order's payer is who paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayerMatch {
    /// The gateway made sure of it, or the card is one of the allowed ones.
    Yes,
    /// Another person or another card paid.
    No,
    /// Nothing proves it, and nothing speaks against it.
    Unknown,
}

/// What [`verify`](crate::verify) compares. It never has the national code or a whole card.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExpectedPayer {
    /// What the gateway makes sure of for this payment.
    pub enforced: Vec<PayerCheck>,
    /// The allowed cards by the SHA-256 of their numbers, with the middle digits hidden.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub cards: BTreeMap<String, String>,
}

fn pattern(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern should be valid")
}

static NATIONAL_CODE: LazyLock<Regex> = LazyLock::new(|| pattern("^[0-9]{10}$"));
static MOBILE: LazyLock<Regex> = LazyLock::new(|| pattern("^09[0-9]{9}$"));
static CARD: LazyLock<Regex> = LazyLock::new(|| pattern("^[0-9]{16}$"));
static HASH: LazyLock<Regex> = LazyLock::new(|| pattern("^[0-9A-F]{64}$"));
/// The start and the end of a card, however the gateway hides the middle.
static MASKED: LazyLock<Regex> = LazyLock::new(|| pattern("^([0-9]{6})[0-9]*[^0-9]+[0-9]*([0-9]{4})$"));

impl Payer {
    /// The only card that may pay, or `None` when there are none or more.
    pub fn card(&self) -> Option<&str> {
        match &*self.cards {
            [card] => Some(card),
            _ => None,
        }
    }

    /// The payer without what people write between the digits of a card, or `None` when a number
    /// doesn't have the right form.
    pub(crate) fn clean(&self) -> Option<Self> {
        let mut cards = Vec::new();
        for card in &self.cards {
            let card = card.replace([' ', '-'], "");
            if !CARD.is_match(&card) {
                return None;
            }
            if !cards.contains(&card) {
                cards.push(card);
            }
        }
        let right = |value: &str, form: &Regex| value.is_empty() || form.is_match(value);

        (right(&self.national_code, &NATIONAL_CODE) && right(&self.mobile, &MOBILE))
            .then(|| Self { cards, ..self.clone() })
    }

    /// What the payment keeps of the payer.
    pub(crate) fn expected(&self, info: &Info) -> Option<ExpectedPayer> {
        if *self == Self::default() {
            return None;
        }
        let cards = self.cards.iter().map(|card| {
            let hash: String = Sha256::digest(card).iter().map(|byte| format!("{byte:02X}")).collect();
            (hash, format!("{}******{}", &card[..6], &card[12..]))
        });

        Some(ExpectedPayer {
            enforced: info.enforces(self),
            cards: cards.collect(),
        })
    }
}

/// Compares who paid with the order's payer.
pub(crate) fn compare(payment: &mut Payment, info: &Info) {
    payment.card_hash.make_ascii_uppercase();
    if !HASH.is_match(&payment.card_hash) {
        payment.card_hash.clear();
    }
    let Some(payer) = &payment.payer else {
        return;
    };
    let hashed = !payment.card_hash.is_empty();
    let card = payment.card.replace([' ', '-'], "");
    // The start and the end of the card are enough for a no, but not for a yes.
    let ends = MASKED
        .captures(&card)
        .map(|ends| format!("{}******{}", &ends[1], &ends[2]));
    let another = !payer.cards.is_empty()
        && (hashed && info.hashes_cards || ends.is_some_and(|ends| payer.cards.values().all(|card| *card != ends)));

    payment.payer_matched = Some(if payer.cards.contains_key(&payment.card_hash) {
        PayerMatch::Yes
    } else if another {
        PayerMatch::No
    } else if payer.enforced.is_empty() {
        PayerMatch::Unknown
    } else {
        PayerMatch::Yes
    });
}

impl Info {
    /// What the gateway makes sure of for this payer. A part that is not in the list goes to the
    /// gateway at most as a hint.
    pub fn enforces(&self, payer: &Payer) -> Vec<PayerCheck> {
        let has = |check: &PayerCheck| match check {
            PayerCheck::NationalCode => !payer.national_code.is_empty(),
            PayerCheck::Mobile => !payer.mobile.is_empty(),
            PayerCheck::Card => payer.card().is_some(),
            PayerCheck::Cards => !payer.cards.is_empty(),
        };

        self.payer_checks.iter().copied().filter(has).collect()
    }
}
