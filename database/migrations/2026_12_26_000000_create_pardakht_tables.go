package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createPardakhtTables(ctx context.Context) error {
	if err := schema.Create(ctx, "pardakht_payments", func(table *schema.Blueprint) {
		table.ID()
		table.String("payment_id").Unique()
		table.String("gateway")
		table.String("status").Index()
		table.BigInteger("amount")
		table.Text("data")
		table.Timestamps()
	}); err != nil {
		return err
	}

	return schema.Create(ctx, "pardakht_events", func(table *schema.Blueprint) {
		table.ID()
		table.String("payment_id").Index()
		table.String("gateway")
		table.String("operation")
		table.String("status")
		table.String("refund_id")
		table.BigInteger("amount")
		table.String("error_code")
		table.String("bank_code")
		table.Text("bank_message")
		table.String("tracking_code")
		table.BigInteger("duration_ms")
		table.Timestamp("created_at")
	})
}
