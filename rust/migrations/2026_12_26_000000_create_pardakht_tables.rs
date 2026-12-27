use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pardakht_payments", |table| {
            table.id();
            table.string("payment_id").unique();
            table.string("gateway");
            table.string("status").index();
            table.big_integer("amount");
            table.text("data");
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("pardakht_events", |table| {
            table.id();
            table.string("payment_id").index();
            table.string("gateway");
            table.string("operation");
            table.string("status");
            table.string("refund_id");
            table.big_integer("amount");
            table.string("error_code");
            table.string("bank_code");
            table.text("bank_message");
            table.string("tracking_code");
            table.big_integer("duration_ms");
            table.timestamp("created_at");
        })
        .await
}
