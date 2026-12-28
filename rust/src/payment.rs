use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Code, Error, ExpectedPayer, Money, PayerMatch, Result};

/// Where a payment or a refund stands. It is the same for all gateways.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Waits for the customer or for [`verify`](crate::verify).
    #[default]
    Pending,
    /// The money is certain but still needs [`settle`](crate::settle).
    Verified,
    /// The money needs nothing more.
    Paid,
    /// The customer left the payment.
    Canceled,
    /// The payment or refund did not happen.
    Failed,
    /// The answer was lost. Ask again, and tell the customer neither yes nor no.
    Unknown,
    /// The payment was undone before the bank settled it.
    Reversed,
    /// The gateway took the refund but has not done it.
    RefundPending,
    /// The money went back to the customer.
    Refunded,
}

impl Status {
    /// The status as JSON and logs have it, such as `refund_pending`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Verified => "verified",
            Self::Paid => "paid",
            Self::Canceled => "canceled",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
            Self::Reversed => "reversed",
            Self::RefundPending => "refund_pending",
            Self::Refunded => "refunded",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One payment, whatever its gateway is. Save it when it starts and after each change, for
/// example in a JSON column, and give it back to the next action.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Payment {
    /// The order's id.
    pub id: String,
    /// The name of the gateway that took it.
    pub gateway: String,
    /// Where it stands.
    pub status: Status,
    /// How much it is.
    pub amount: Money,
    /// The gateway's name for the payment before it is paid.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub token: String,
    /// The gateway's number for the paid payment, which the customer gives to support.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub tracking_code: String,
    /// The bank's own number, where the gateway tells it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reference: String,
    /// The customer's card, with the middle digits hidden.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub card: String,
    /// The SHA-256 of the card's number in upper case, where the gateway tells it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub card_hash: String,
    /// Whether the order's payer is who paid. It is `None` before [`verify`](crate::verify), and
    /// for an order without a payer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payer_matched: Option<PayerMatch>,
    /// What `verify` compares the payer with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payer: Option<ExpectedPayer>,
    /// What the gateway needs in later requests.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub meta: BTreeMap<String, String>,
    /// Where the customer pays. [`redirect`](crate::redirect()) sends them there.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub redirect_url: String,
    /// The fields that the browser must post to `redirect_url`, for the banks that need them.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub redirect_fields: BTreeMap<String, String>,
    /// An earlier call verified the payment. Whether the order was delivered after it is something
    /// only the order knows.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub already_verified: bool,
}

impl Payment {
    /// Whether the money is certain.
    pub const fn paid(&self) -> bool {
        matches!(self.status, Status::Verified | Status::Paid)
    }

    /// The value under a key of `meta`, or an empty one.
    pub fn meta(&self, key: &str) -> &str {
        self.meta.get(key).map_or("", String::as_str)
    }

    /// For a [`Gateway`](crate::Gateway) that tells the amount only after it took the money.
    /// Another amount needs a person to look, so the payment is neither paid nor failed.
    ///
    /// # Errors
    ///
    /// Returns [`Code::AmountMismatch`] when `amount` is not the payment's.
    pub fn took(&self, amount: Money) -> Result<()> {
        if amount == self.amount {
            return Ok(());
        }
        let mut error = Error::new(Code::AmountMismatch, "", format!("the gateway took {amount}"));
        error.status = Some(Status::Unknown);

        Err(error)
    }
}

/// Money on its way back to the customer. Save it like a [`Payment`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Refund {
    /// The application's own id of the refund. Give each refund a new one, and send the same refund
    /// again only with the same id: that is how the package knows that it was sent before.
    pub id: String,
    /// How much goes back.
    pub amount: Money,
    /// Why, for the gateways that keep it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// Where it stands.
    pub status: Status,
    /// The gateway's number for the refund.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub tracking_code: String,
}
