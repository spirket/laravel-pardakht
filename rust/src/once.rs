//! Money that goes out never goes twice. Most gateways don't get the application's id of a refund,
//! so they can't know a repeat.

use std::time::Duration;

use laravel::cache;
use laravel::time::ExactDuration;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::client::{key, quietly};
use crate::{Code, Error, Payment, Refund, Result, Status};

/// How long a refund or a payout is remembered.
const REMEMBERED_FOR: Duration = Duration::from_secs(30 * 86_400);

/// A refund or a payout that went to the gateway.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Remembered<T> {
    pub sent: T,
    /// False until the gateway's answer comes, and stays so when the answer was lost.
    pub answered: bool,
}

impl<T> Remembered<T> {
    /// Gives a repeat the answer of the first, or [`Code::UnknownResult`] when that was lost. `same` is
    /// whether it is a repeat, and not something else with the id of the first.
    pub fn repeat(self, same: bool, what: &mut T) -> Result<()> {
        if !same {
            let message = "the id was used before with another amount or receiver";
            return Err(Error::new(Code::DuplicateOrder, "", message));
        }
        *what = self.sent;
        if !self.answered {
            let message = "it was sent before, and the answer was lost";
            return Err(Error::new(Code::UnknownResult, "", message));
        }

        Ok(())
    }
}

pub fn refund_key(payment: &Payment, refund: &Refund) -> String {
    key(&["refund", &payment.gateway, &payment.token, &payment.id, &refund.id])
}

pub async fn recall<T: DeserializeOwned>(key: &str) -> Option<Remembered<T>> {
    quietly("no cache", cache::get(key).await).flatten()
}

pub async fn remember<T: Serialize + Sync>(key: &str, sent: &T, answered: bool) {
    let remembered = Remembered { sent, answered };
    quietly(
        "not remembered",
        cache::put(key, &remembered, ExactDuration::from(REMEMBERED_FOR)).await,
    );
}

pub async fn forget(key: &str) {
    quietly("not forgotten", cache::forget(key).await);
}

/// Remembers how sending ended, or forgets it when the gateway surely did nothing.
pub async fn ended<T: Serialize + Sync>(key: &str, sent: &T, result: &Result<()>) {
    match result {
        Err(error) if certain(error) => forget(key).await,
        _ => remember(key, sent, result.is_ok()).await,
    }
}

fn certain(error: &Error) -> bool {
    error.status != Some(Status::Unknown)
        && !error.code.uncertain()
        && !matches!(
            error.code,
            Code::GatewayUnreachable | Code::DuplicateOrder | Code::InProgress
        )
}
