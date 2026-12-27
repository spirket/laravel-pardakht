package migrations

import (
	"context"

	"go.laravel.com/schema"
)

// The payments that wait for a verify, and the events that are old enough to
// delete, without a read of the whole table.
func addIndexesToPardakhtTables(ctx context.Context) error {
	if err := schema.Alter(ctx, "pardakht_payments", func(table *schema.Blueprint) {
		table.Index("status", "updated_at")
		table.DropIndex("pardakht_payments_status_index")
	}); err != nil {
		return err
	}

	return schema.Alter(ctx, "pardakht_events", func(table *schema.Blueprint) {
		table.Index("created_at")
	})
}
