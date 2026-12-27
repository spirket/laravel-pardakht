package pardakht

import (
	"context"
	"encoding/json"
	"errors"
	"log/slog"
	"maps"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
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

// store keeps the payment and the event, each by itself, so that one that can't be
// stored doesn't take the other with it.
func store(ctx context.Context, e Event) error {
	var err error
	asked := e.Operation == OpStatus && e.Err != nil // the payment is as the application had it
	if e.Refund == nil && !asked {                   // a refund doesn't change its payment
		err = apart(ctx, func(ctx context.Context) error { return storePayment(ctx, e) })
	}

	event := StoredEvent{
		PaymentID: e.Payment.ID, Gateway: e.Payment.Gateway, Operation: e.Operation, Status: e.Payment.Status,
		Amount: e.Payment.Amount.Rial(), TrackingCode: short(e.Payment.TrackingCode), DurationMS: e.Duration.Milliseconds(),
	}
	if e.Refund != nil {
		event.RefundID, event.Status, event.Amount, event.TrackingCode = e.Refund.ID, e.Refund.Status, e.Refund.Amount.Rial(), short(e.Refund.TrackingCode)
	}
	if e.Err != nil {
		event.ErrorCode, event.BankCode, event.BankMessage = e.Err.Code, short(e.Err.BankCode), maskText(e.Err.BankMessage)
	}

	return errors.Join(err, apart(ctx, func(ctx context.Context) error { return model.Create(ctx, &event) }))
}

// storePayment writes a payment over the one that is there, unless that one is
// further. Operations of one payment can end in another order than they began.
func storePayment(ctx context.Context, e Event) error {
	data, err := json.Marshal(e.Payment)
	if err != nil {
		return err
	}
	now := time.Now()
	values := db.Values{"gateway": e.Payment.Gateway, "status": string(e.Payment.Status), "amount": e.Payment.Amount.Rial(), "data": string(data), "updated_at": now}
	update := func() (bool, error) {
		if e.Operation == OpStart && e.Err != nil { // it has no token, and the one that is there may have
			return false, nil
		}
		changed, err := db.Table("pardakht_payments").Where("payment_id", "=", e.Payment.ID).WhereNotIn("status", further(e)).Update(ctx, values)

		return changed > 0, err
	}
	insert := func() (bool, error) {
		row := maps.Clone(values)
		row["payment_id"], row["created_at"] = e.Payment.ID, now
		added, err := db.Table("pardakht_payments").InsertOrIgnore(ctx, row)

		return added > 0, err
	}
	steps := []func() (bool, error){update, insert, update} // the last one for a row that came in between
	if e.Operation == OpStart {
		steps = steps[1:]
	}
	for _, step := range steps {
		if done, err := step(); done || err != nil {
			return err
		}
	}

	return nil
}

// further returns the statuses that the event's payment doesn't replace.
func further(e Event) []string {
	status := e.Payment.Status
	switch {
	case status == StatusReversed:
		return []string{""}
	case status == StatusPaid,
		status == StatusUnknown && e.Operation == OpReverse,
		(status == StatusFailed || status == StatusCanceled) && e.Operation == OpStatus:
		return []string{string(StatusReversed)}
	case status == StatusVerified:
		return []string{string(StatusReversed), string(StatusPaid)}
	}

	return []string{string(StatusReversed), string(StatusPaid), string(StatusVerified)}
}

// apart runs a query so that its failure doesn't end the transaction that the
// application may have open, which PostgreSQL would otherwise do.
func apart(ctx context.Context, query func(ctx context.Context) error) error {
	if db.InTransaction(ctx) {
		return db.Transaction(ctx, query)
	}

	return query(ctx)
}

// short cuts what its column has no place for.
func short(text string) string {
	if letters := []rune(text); len(letters) > 255 {
		return string(letters[:254]) + "…"
	}

	return text
}

// storedRefund returns a refund that the events tell of, when the package keeps
// them. A refund that failed counts only when the gateway said so later: another
// one can fail before it is sent.
func (p *Pardakht) storedRefund(ctx context.Context, payment Payment, refund Refund) (before remembered[Refund], found bool) {
	if !p.config.Store {
		return before, false
	}
	var events []StoredEvent
	err := apart(ctx, func(ctx context.Context) (err error) {
		events, err = model.Query[StoredEvent]().Where("payment_id", "=", payment.ID).Where("refund_id", "=", refund.ID).OrderByDesc("id").Get(ctx)

		return err
	})
	if err != nil {
		slog.ErrorContext(ctx, "pardakht: no events", "error", err)
	}
	for _, event := range events {
		switch event.Status {
		case StatusRefundPending, StatusRefunded, StatusUnknown:
			refund.Amount, refund.Status, refund.TrackingCode = Rial(event.Amount), event.Status, event.TrackingCode

			return remembered[Refund]{refund, event.Status != StatusUnknown}, true
		case StatusFailed:
			if event.Operation == OpRefundStatus && (event.ErrorCode == "" || event.ErrorCode == RefundNotFound) {
				return before, false
			}
		}
	}

	return before, false
}

// Find returns a payment from the package's own table, which PARDAKHT_STORE
// turns on. A payment that isn't there is a [go.laravel.com/db.NotFoundError].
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
