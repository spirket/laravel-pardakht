use std::error::Error as StdError;
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{Operation, Payment, Payout, Refund, Status};

/// The result of every action and query.
pub type Result<T> = std::result::Result<T, Error>;

/// Why a request to a gateway failed. It is the same for all gateways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// The server's IP is not the one in the gateway's panel.
    InvalidIp,
    /// The merchant's id is wrong.
    InvalidMerchant,
    /// The merchant's id or the IP is wrong; the gateway has one code for both.
    InvalidMerchantOrIp,
    /// The key, user name, or password is wrong.
    InvalidCredentials,
    /// The gateway stopped the merchant's account.
    MerchantInactive,
    /// The account can't do this.
    NotAllowed,
    /// The callback's address is wrong, or not on the account's domain.
    InvalidCallbackUrl,
    /// A field is missing or wrong.
    InvalidRequest,
    /// The gateway doesn't take this amount.
    AmountOutOfRange,
    /// The gateway already has this order's id.
    DuplicateOrder,
    /// Try later.
    TooManyRequests,
    /// The gateway can't do this; nothing was sent.
    Unsupported,
    /// The customer left the payment.
    Canceled,
    /// The customer did not pay.
    NotPaid,
    /// The credit service refuses this customer.
    CustomerNotEligible,
    /// Another person's card, or another card, tried to pay. The money goes back to it.
    PayerMismatch,
    /// The gateway has no such payment.
    PaymentNotFound,
    /// The callback is of another payment.
    CallbackMismatch,
    /// The gateway has another amount.
    AmountMismatch,
    /// It is too late to verify; the money goes back to the customer.
    VerifyExpired,
    /// The payment can't do this now.
    InvalidState,
    /// The customer is still at the bank, or another request works on the payment.
    InProgress,
    /// The payment can't be given back.
    RefundNotAllowed,
    /// It is too late to give it back.
    RefundExpired,
    /// The refund is more than the payment.
    RefundExceedsPayment,
    /// The refund never arrived, and it is safe to send it again.
    RefundNotFound,
    /// The gateway tried and could not.
    RefundFailed,
    /// The company has nothing under this number.
    NotFound,
    /// The shop's own account at the company doesn't have the money.
    InsufficientBalance,
    /// The gateway or its bank has a problem.
    GatewayError,
    /// No answer, and nothing changed there.
    GatewayUnreachable,
    /// No answer, and it may have changed something there.
    UnknownResult,
    /// The gateway's documentation doesn't have the code.
    UnknownError,
}

impl Code {
    /// The code as JSON and logs have it, such as `invalid_ip`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidIp => "invalid_ip",
            Self::InvalidMerchant => "invalid_merchant",
            Self::InvalidMerchantOrIp => "invalid_merchant_or_ip",
            Self::InvalidCredentials => "invalid_credentials",
            Self::MerchantInactive => "merchant_inactive",
            Self::NotAllowed => "not_allowed",
            Self::InvalidCallbackUrl => "invalid_callback_url",
            Self::InvalidRequest => "invalid_request",
            Self::AmountOutOfRange => "amount_out_of_range",
            Self::DuplicateOrder => "duplicate_order",
            Self::TooManyRequests => "too_many_requests",
            Self::Unsupported => "unsupported",
            Self::Canceled => "canceled",
            Self::NotPaid => "not_paid",
            Self::CustomerNotEligible => "customer_not_eligible",
            Self::PayerMismatch => "payer_mismatch",
            Self::PaymentNotFound => "payment_not_found",
            Self::CallbackMismatch => "callback_mismatch",
            Self::AmountMismatch => "amount_mismatch",
            Self::VerifyExpired => "verify_expired",
            Self::InvalidState => "invalid_state",
            Self::InProgress => "in_progress",
            Self::RefundNotAllowed => "refund_not_allowed",
            Self::RefundExpired => "refund_expired",
            Self::RefundExceedsPayment => "refund_exceeds_payment",
            Self::RefundNotFound => "refund_not_found",
            Self::RefundFailed => "refund_failed",
            Self::NotFound => "not_found",
            Self::InsufficientBalance => "insufficient_balance",
            Self::GatewayError => "gateway_error",
            Self::GatewayUnreachable => "gateway_unreachable",
            Self::UnknownResult => "unknown_result",
            Self::UnknownError => "unknown_error",
        }
    }

    /// Whether the gateway may have done what it was asked.
    pub(crate) const fn uncertain(self) -> bool {
        matches!(self, Self::UnknownResult | Self::GatewayError | Self::UnknownError)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A request that failed.
#[derive(Clone, Debug)]
pub struct Error {
    /// Why it failed.
    pub code: Code,
    /// The gateway's own code.
    pub bank_code: String,
    /// The gateway's own message.
    pub bank_message: String,
    /// The gateway's name.
    pub gateway: String,
    /// What was asked of it.
    pub operation: Option<Operation>,
    /// Where the payment, refund, or payout stands now. An inquiry has none.
    pub status: Option<Status>,
    /// The payment as it stands now, for you to save.
    pub payment: Option<Box<Payment>>,
    /// The refund as it stands now, of [`refund`](crate::refund()) and
    /// [`refund_status`](crate::refund_status).
    pub refund: Option<Box<Refund>>,
    /// The payout as it stands now, of the actions and the query for payouts.
    pub payout: Option<Box<Payout>>,
    pub(crate) source: Option<Arc<dyn StdError + Send + Sync>>,
}

impl Error {
    /// The error that a [`Gateway`](crate::Gateway) gives for its own code and message. The action
    /// adds the rest.
    pub fn new(code: Code, bank_code: impl Into<String>, bank_message: impl Into<String>) -> Self {
        Self {
            code,
            bank_code: bank_code.into(),
            bank_message: bank_message.into(),
            gateway: String::new(),
            operation: None,
            status: None,
            payment: None,
            refund: None,
            payout: None,
            source: None,
        }
    }

    pub(crate) fn caused(code: Code, source: impl fmt::Display) -> Self {
        Self {
            source: Some(Arc::from(Box::<dyn StdError + Send + Sync>::from(source.to_string()))),
            ..Self::new(code, "", "")
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pardakht: {}: ", self.gateway)?;
        if let Some(operation) = self.operation {
            write!(f, "{operation}: ")?;
        }
        write!(f, "{}", self.code)?;
        if !self.bank_code.is_empty() {
            write!(f, " ({})", self.bank_code)?;
        }
        if !self.bank_message.is_empty() {
            write!(f, ": {}", self.bank_message)?;
        }

        Ok(())
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source.as_deref().map(|source| source as &(dyn StdError + 'static))
    }
}
