use laravel::db::{self, col, values};
use serde::Serialize;

use crate::once::Remembered;
use crate::{Money, Operation, OperationFinished, Payment, Refund, Status, mask};

/// One operation in the history of a payment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, db::FromRow)]
#[allow(missing_docs)]
pub struct StoredEvent {
    pub id: i64,
    pub payment_id: String,
    pub gateway: String,
    pub operation: String,
    pub status: String,
    pub refund_id: String,
    /// Of the refund, or of the payment.
    pub amount: i64,
    pub error_code: String,
    pub bank_code: String,
    pub bank_message: String,
    pub tracking_code: String,
    pub duration_ms: i64,
    pub created_at: laravel::time::Timestamp,
}

/// Keeps the payment and the event, each by itself, so that one that can't be stored doesn't take the
/// other with it.
pub async fn add(event: &OperationFinished) -> laravel::Result<()> {
    let OperationFinished {
        payment, refund, error, ..
    } = event;
    // When asking failed, the payment is as the application had it. A refund doesn't change its
    // payment.
    let asked = event.operation == Operation::Status && error.is_some();
    let kept = if refund.is_none() && !asked {
        apart(add_payment(event)).await
    } else {
        Ok(())
    };

    let (status, amount, tracking_code) = refund
        .as_ref()
        .map_or((payment.status, payment.amount, &payment.tracking_code), |refund| {
            (refund.status, refund.amount, &refund.tracking_code)
        });
    let added = db::table("pardakht_events").insert(values! {
        payment_id: payment.id.as_str(),
        gateway: payment.gateway.as_str(),
        operation: event.operation.as_str(),
        status: status.as_str(),
        refund_id: refund.as_ref().map_or("", |refund| refund.id.as_str()),
        amount: amount.rials(),
        error_code: error.as_ref().map_or("", |error| error.code.as_str()),
        bank_code: error.as_ref().map_or_else(String::new, |error| short(&error.bank_code)),
        bank_message: error.as_ref().map_or_else(String::new, |error| mask::text(&error.bank_message)),
        tracking_code: short(tracking_code),
        duration_ms: i64::try_from(event.duration_ms).unwrap_or(i64::MAX),
        created_at: laravel::now(),
    });
    apart(added).await?;

    kept
}

/// Writes a payment over the one that is there, unless that one is further. Operations of one payment
/// can end in another order than they began.
async fn add_payment(event: &OperationFinished) -> laravel::Result<()> {
    let payment = &event.payment;
    let starts = event.operation == Operation::Start;
    let (now, data) = (laravel::now(), serde_json::to_string(payment)?);
    let update = async || -> laravel::Result<bool> {
        if starts && event.error.is_some() {
            return Ok(false); // it has no token, and the payment that is there may have one
        }
        let changed = db::table("pardakht_payments")
            .filter(col("payment_id").eq(payment.id.as_str()) & !col("status").is_in(further(event).to_vec()))
            .update(values! {
                gateway: payment.gateway.as_str(),
                status: payment.status.as_str(),
                amount: payment.amount.rials(),
                data: data.as_str(),
                updated_at: now.clone(),
            })
            .await?;

        Ok(changed > 0)
    };
    if !starts && update().await? {
        return Ok(());
    }
    let added = db::table("pardakht_payments")
        .insert_or_ignore(values! {
            payment_id: payment.id.as_str(),
            gateway: payment.gateway.as_str(),
            status: payment.status.as_str(),
            amount: payment.amount.rials(),
            data: data.as_str(),
            created_at: now.clone(),
            updated_at: now.clone(),
        })
        .await?;
    if added == 0 {
        update().await?; // for a row that came in between
    }

    Ok(())
}

/// The statuses that the event's payment doesn't replace.
fn further(event: &OperationFinished) -> &'static [&'static str] {
    match (event.payment.status, event.operation) {
        (Status::Reversed, _) => &[],
        (Status::Paid, _)
        | (Status::Unknown, Operation::Reverse)
        | (Status::Failed | Status::Canceled, Operation::Status) => &["reversed"],
        (Status::Verified, _) => &["reversed", "paid"],
        _ => &["reversed", "paid", "verified"],
    }
}

/// Runs a query so that its failure doesn't end the transaction that the application may have open,
/// which PostgreSQL would otherwise do.
async fn apart<T>(query: impl Future<Output = laravel::Result<T>>) -> laravel::Result<T> {
    if db::in_transaction()? {
        return db::transaction(async |_| query.await).await;
    }

    query.await
}

/// Cuts what its column has no place for.
fn short(text: &str) -> String {
    match text.char_indices().nth(255) {
        Some(_) => text.chars().take(254).chain(['…']).collect(),
        None => text.to_owned(),
    }
}

/// A refund that the events tell of. One that failed counts only when the gateway said so later:
/// another one can fail before it is sent.
pub async fn sent(payment: &Payment, refund: &Refund) -> laravel::Result<Option<Remembered<Refund>>> {
    let events: Vec<StoredEvent> = apart(
        db::table("pardakht_events")
            .filter(col("payment_id").eq(payment.id.as_str()) & col("refund_id").eq(refund.id.as_str()))
            .order_by(col("id").desc())
            .get(),
    )
    .await?;
    for event in events {
        let status = match event.status.as_str() {
            "refund_pending" => Status::RefundPending,
            "refunded" => Status::Refunded,
            "unknown" => Status::Unknown,
            "failed"
                if event.operation == "refund_status" && ["", "refund_not_found"].contains(&&*event.error_code) =>
            {
                return Ok(None);
            }
            _ => continue,
        };
        return Ok(Some(Remembered {
            sent: Refund {
                amount: Money::rial(event.amount),
                status,
                tracking_code: event.tracking_code,
                ..refund.clone()
            },
            answered: status != Status::Unknown,
        }));
    }

    Ok(None)
}

/// A payment from the package's own table, which `PARDAKHT_STORE` turns on.
///
/// # Errors
///
/// Returns the errors of the database.
pub async fn find(id: &str) -> laravel::Result<Option<Payment>> {
    let data: Option<String> = db::table("pardakht_payments")
        .filter(col("payment_id").eq(id))
        .value("data")
        .await?;

    Ok(data.map(|data| serde_json::from_str(&data)).transpose()?)
}

/// What happened to a payment, oldest first. It needs `PARDAKHT_STORE` like [`find`].
///
/// # Errors
///
/// Returns the errors of the database.
pub async fn history(id: &str) -> laravel::Result<Vec<StoredEvent>> {
    db::table("pardakht_events")
        .filter(col("payment_id").eq(id))
        .order_by("id")
        .get()
        .await
}
