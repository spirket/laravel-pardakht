package pardakht

import (
	"context"
	"encoding/json"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/schema"
)

type storedPayment struct {
	ID        int64
	PaymentID string
	Gateway   string
	Status    string
	Amount    int64
	Data      string // the whole [Payment] as JSON
	CreatedAt time.Time
	UpdatedAt time.Time
}

func (storedPayment) TableName() string { return "pardakht_payments" }

// StoredEvent is one operation in the history of a payment.
type StoredEvent struct {
	ID           int64     `json:"id"`
	PaymentID    string    `json:"payment_id"`
	Gateway      string    `json:"gateway"`
	Operation    Operation `json:"operation"`
	Status       Status    `json:"status"`
	RefundID     string    `json:"refund_id"`
	Amount       int64     `json:"amount"` // of the refund, or of the payment
	ErrorCode    Code      `json:"error_code"`
	BankCode     string    `json:"bank_code"`
	BankMessage  string    `json:"bank_message"`
	TrackingCode string    `json:"tracking_code"`
	DurationMS   int64     `json:"duration_ms" db:"duration_ms"`
	CreatedAt    time.Time `json:"created_at"`
}

// TableName returns the table of the events.
func (StoredEvent) TableName() string { return "pardakht_events" }

var migrations = []db.Migration{{Name: "2026_12_26_000000_create_pardakht_tables", Run: func(ctx context.Context) error {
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
}}}

func store(ctx context.Context, e Event) error {
	if e.Refund == nil { // a refund doesn't change its payment
		data, err := json.Marshal(e.Payment)
		if err != nil {
			return err
		}
		stored := []storedPayment{{PaymentID: e.Payment.ID, Gateway: e.Payment.Gateway, Status: string(e.Payment.Status), Amount: e.Payment.Amount.Rial(), Data: string(data)}}
		if _, err := model.Upsert(ctx, stored, []string{"payment_id"}, "gateway", "status", "amount", "data", "updated_at"); err != nil {
			return err
		}
	}

	event := StoredEvent{
		PaymentID: e.Payment.ID, Gateway: e.Payment.Gateway, Operation: e.Operation, Status: e.Payment.Status,
		Amount: e.Payment.Amount.Rial(), TrackingCode: e.Payment.TrackingCode, DurationMS: e.Duration.Milliseconds(),
	}
	if e.Refund != nil {
		event.RefundID, event.Status, event.Amount, event.TrackingCode = e.Refund.ID, e.Refund.Status, e.Refund.Amount.Rial(), e.Refund.TrackingCode
	}
	if e.Err != nil {
		event.ErrorCode, event.BankCode, event.BankMessage = e.Err.Code, e.Err.BankCode, maskText(e.Err.BankMessage)
	}

	return model.Create(ctx, &event)
}

// Find returns a payment from the package's own table, which PARDAKHT_STORE
// turns on. A payment that isn't there is a [db.NotFoundError].
func Find(ctx context.Context, id string) (Payment, error) {
	stored, err := model.Query[storedPayment]().Where("payment_id", "=", id).First(ctx)
	if err != nil {
		return Payment{}, err
	}
	var payment Payment

	return payment, json.Unmarshal([]byte(stored.Data), &payment)
}

// History returns what happened to a payment, oldest first. It needs
// PARDAKHT_STORE like [Find].
func History(ctx context.Context, id string) ([]StoredEvent, error) {
	return model.Query[StoredEvent]().Where("payment_id", "=", id).OrderBy("id").Get(ctx)
}
