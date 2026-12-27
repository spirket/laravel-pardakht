use std::time::Duration;

use laravel::stream::{self, StreamExt};
use laravel::time::ExactDuration;

use crate::run::{Command, Pardakht, Subject};
use crate::{Info, Money, Payment, Refund, Result};

/// The gateways of the application, in the order of the provider.
///
/// # Errors
///
/// Returns an error when the provider isn't in the application.
pub async fn gateways() -> Result<Vec<Info>> {
    Ok(Pardakht::resolve()
        .await?
        .gateways
        .iter()
        .map(|gateway| gateway.info())
        .collect())
}

/// The gateways that take the amount, for a checkout page. It asks the services that decide by
/// themselves, all at once, and leaves out those that refuse or don't answer in 5 seconds.
///
/// # Errors
///
/// Returns an error when the provider isn't in the application.
pub async fn available(amount: Money) -> Result<Vec<Info>> {
    let mut pardakht = Pardakht::resolve().await?;
    pardakht.client.timeout = pardakht.client.timeout.min(ExactDuration::from(Duration::from_secs(5)));

    let asked: Vec<_> = pardakht
        .gateways
        .iter()
        .map(|gateway| (gateway.info(), gateway.asks_eligibility()))
        .filter(|(info, _)| info.takes(amount))
        .collect();
    let answers = asked.into_iter().map(|(mut info, asks)| {
        let pardakht = pardakht.clone();
        async move {
            if asks {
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

            Some(info)
        }
    });

    Ok(stream::iter(answers)
        .buffered(16)
        .filter_map(async |info| info)
        .collect()
        .await)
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
