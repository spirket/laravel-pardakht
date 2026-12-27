use laravel::db::Transaction;

/// The payments that wait for a verify, and the events that are old enough to delete, without a
/// read of the whole table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("pardakht_payments", |table| {
            table.index(["status", "updated_at"]);
            table.drop_index("pardakht_payments_status_index");
        })
        .await?;
    tx.schema()
        .alter("pardakht_events", |table| {
            table.index(["created_at"]);
        })
        .await
}
