use laravel::db::{self, col, values};
use serde::Serialize;

use crate::{OperationFinished, Payment, mask};

laravel::db::migrations!(pub fn migrations = "migrations");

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

pub async fn add(event: &OperationFinished) -> laravel::Result<()> {
    let OperationFinished {
        payment, refund, error, ..
    } = event;
    let now = laravel::now();
    // A refund doesn't change its payment.
    if refund.is_none() {
        db::table("pardakht_payments")
            .upsert(
                values! {
                    payment_id: payment.id.as_str(),
                    gateway: payment.gateway.as_str(),
                    status: payment.status.as_str(),
                    amount: payment.amount.rials(),
                    data: serde_json::to_string(payment)?,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                },
                ["payment_id"],
                ["gateway", "status", "amount", "data", "updated_at"],
            )
            .await?;
    }
    let (status, amount, tracking_code) = refund
        .as_ref()
        .map_or((payment.status, payment.amount, &payment.tracking_code), |refund| {
            (refund.status, refund.amount, &refund.tracking_code)
        });
    db::table("pardakht_events")
        .insert(values! {
            payment_id: payment.id.as_str(),
            gateway: payment.gateway.as_str(),
            operation: event.operation.as_str(),
            status: status.as_str(),
            refund_id: refund.as_ref().map_or("", |refund| refund.id.as_str()),
            amount: amount.rials(),
            error_code: error.as_ref().map_or("", |error| error.code.as_str()),
            bank_code: error.as_ref().map_or("", |error| error.bank_code.as_str()),
            bank_message: error.as_ref().map_or_else(String::new, |error| mask::text(&error.bank_message)),
            tracking_code: tracking_code.as_str(),
            duration_ms: i64::try_from(event.duration_ms).unwrap_or(i64::MAX),
            created_at: now.clone(),
        })
        .await?;

    Ok(())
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
