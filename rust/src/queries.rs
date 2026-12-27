use std::collections::HashSet;
use std::time::Duration;

use laravel::stream::{self, StreamExt};
use laravel::time::ExactDuration;

use crate::run::{Command, Pardakht, Subject};
use crate::{Info, Money, Payment, Refund, Result};

/// The gateways that take new payments, in the order of the provider or by the priority of the
/// application's accounts.
///
/// # Errors
///
/// Returns an error when the provider isn't in the application, or the accounts can't be read.
pub async fn gateways() -> Result<Vec<Info>> {
    let pardakht = Pardakht::resolve().await?;

    Ok(pardakht.active()?.into_iter().map(|one| one.info.clone()).collect())
}

/// The gateways that take the amount, for a checkout page. It asks the services that decide by
/// themselves, all at once, and leaves out those that refuse or don't answer in 5 seconds. Of several
/// accounts of the application at one gateway, only the first is there.
///
/// # Errors
///
/// Returns an error when the provider isn't in the application, or the accounts can't be read.
pub async fn available(amount: Money) -> Result<Vec<Info>> {
    let mut pardakht = Pardakht::resolve().await?;
    pardakht.client.timeout = pardakht.client.timeout.min(ExactDuration::from(Duration::from_secs(5)));

    let asked: Vec<_> = pardakht
        .active()?
        .into_iter()
        .filter(|one| one.info.takes(amount))
        .cloned()
        .collect();
    let answers = asked.into_iter().map(|one| {
        let pardakht = pardakht.clone();
        async move {
            let mut info = one.info.clone();
            if one.gateway().is_ok_and(|gateway| gateway.asks_eligibility()) {
                let payment = Payment {
                    gateway: info.name.clone(),
                    amount,
                    ..Payment::default()
                };
                let subject = Subject {
                    payment,
                    ..Subject::default()
                };
                let answer = pardakht.run(Command::Eligible, subject).await.ok()?;
                info.note = Some(answer.eligibility).filter(|note| note.eligible);
                info.note.as_ref()?;
            }

            Some((one.driver().map(str::to_owned), info))
        }
    });

    let choices: Vec<_> = stream::iter(answers).buffered(16).collect().await;
    let mut drivers = HashSet::new();

    Ok(choices
        .into_iter()
        .flatten()
        .filter(|(driver, _)| driver.as_ref().is_none_or(|driver| drivers.insert(driver.clone())))
        .map(|(_, info)| info)
        .collect())
}

/// Asks the gateway where a payment stands, and changes nothing there. A paid payment that was not
/// verified yet is still pending: only [`verify`](crate::verify) makes the money certain.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn status(payment: &Payment) -> Result<Payment> {
    let subject = Subject {
        payment: payment.clone(),
        ..Subject::default()
    };

    Pardakht::resolve()
        .await?
        .run(Command::Status, subject)
        .await
        .map(|subject| subject.payment)
}

/// Asks the gateway where a refund stands. After [`Code::RefundNotFound`](crate::Code) the refund
/// never arrived, and it is safe to send it again.
///
/// # Errors
///
/// Returns why the gateway didn't tell.
pub async fn refund_status(payment: &Payment, refund: Refund) -> Result<Refund> {
    let subject = Subject {
        payment: payment.clone(),
        refund: Some(refund),
        ..Subject::default()
    };
    let subject = Pardakht::resolve().await?.run(Command::RefundStatus, subject).await?;

    Ok(subject.refund.unwrap_or_default())
}
