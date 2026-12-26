package pardakht

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"log/slog"
	"slices"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/event"
	"go.laravel.com/log"
)

// Operation is what was asked of a gateway.
type Operation string

// The operations, as logs and events name them.
const (
	OpStart        Operation = "start"
	OpVerify       Operation = "verify"
	OpSettle       Operation = "settle"
	OpReverse      Operation = "reverse"
	OpRefund       Operation = "refund"
	OpDeliver      Operation = "deliver"
	OpUpdate       Operation = "update"
	OpStatus       Operation = "status"
	OpRefundStatus Operation = "refund_status"
	OpEligible     Operation = "eligible"
)

// changes reports whether the operation changes something at the gateway.
func (o Operation) changes() bool {
	return !slices.Contains([]Operation{OpStatus, OpRefundStatus, OpEligible}, o)
}

// Event tells the application's listeners that an operation ended, well or
// not.
type Event struct {
	Operation Operation
	Payment   Payment
	Refund    *Refund // of [RefundPayment] and [RefundStatus]
	Err       *Error  // nil when it went well
	Duration  time.Duration
}

// run does one operation at the payment's gateway, and everything around it
// that is the same for all gateways. work changes payment and refund.
func run[C any](ctx context.Context, op Operation, payment *Payment, refund *Refund, work func(ctx context.Context, gateway C) error) error {
	p, started := from(ctx), time.Now()
	ctx = log.With(ctx, "payment_id", payment.ID, "gateway", payment.Gateway, "operation", string(op))

	var err error
	gateway := p.named[payment.Gateway]
	if able, ok := gateway.(C); ok {
		if op.changes() {
			// A customer who closes the browser must not stop a request that
			// moves money.
			ctx = context.WithoutCancel(ctx)
			err = locked(ctx, p, payment, func() error { return work(ctx, able) })
		} else {
			err = work(ctx, able)
		}
	} else if gateway == nil {
		err = Fail(Unsupported, "", "no gateway has this name")
	} else {
		err = Fail(Unsupported, "", "")
	}

	e := standard(err, op, payment.Gateway)
	if e != nil {
		if e.Status == "" {
			if refund != nil {
				e.Status = e.refundStatus(refund.Status)
			} else {
				e.Status = e.paymentStatus(payment.Status)
			}
		}
		if refund != nil {
			refund.Status = e.Status
		} else {
			payment.Status = e.Status
		}
	}
	p.record(ctx, Event{op, *payment, refund, e, time.Since(started)})
	if e != nil {
		return e
	}

	return nil
}

// standard returns err as an [Error] of the operation.
func standard(err error, op Operation, gateway string) *Error {
	if err == nil {
		return nil
	}
	e, ok := errors.AsType[*Error](err)
	if !ok {
		e = &Error{Code: UnknownError, Err: err}
	}
	e.Operation, e.Gateway = op, gateway
	if e.Code == GatewayUnreachable && op.changes() && op != OpStart {
		e.Code = UnknownResult
	}

	return e
}

// locked runs work while no other request changes the payment.
func locked(ctx context.Context, p *Pardakht, payment *Payment, work func() error) error {
	if payment.Token == "" { // it has not started
		return work()
	}
	lock := cache.Lock(cacheKey("lock", payment.Gateway, payment.Token), 6*p.config.Timeout)
	if err := lock.Block(ctx, p.config.Timeout); err != nil {
		if _, busy := errors.AsType[*cache.LockTimeoutError](err); busy {
			return &Error{Code: InProgress, Err: err}
		}
		// Gateways refuse most repeats themselves, so a cache that is down
		// must not keep a paid order from its money.
		slog.ErrorContext(ctx, "pardakht: no lock", "error", err)

		return work()
	}
	defer lock.Release(ctx)

	return work()
}

// cacheKey hides the parts, because a gateway's token can be a secret.
func cacheKey(parts ...string) string {
	hash := sha256.New()
	for _, part := range parts {
		hash.Write([]byte(part + "\n"))
	}

	return "pardakht:" + hex.EncodeToString(hash.Sum(nil))[:40]
}

// record logs, stores, and announces an operation. None of them can make a
// payment fail that went well.
func (p *Pardakht) record(ctx context.Context, e Event) {
	level, message := slog.LevelInfo, "pardakht: "+string(e.Operation)
	attrs := []any{"amount", e.Payment.Amount.Rial(), "status", e.Payment.Status, "tracking_code", e.Payment.TrackingCode, "duration_ms", e.Duration.Milliseconds()}
	if e.Refund != nil {
		attrs = append(attrs, "refund_id", e.Refund.ID, "refund_amount", e.Refund.Amount.Rial(), "refund_status", e.Refund.Status)
	}
	if e.Err != nil {
		attrs = append(attrs, "error", e.Err.Code, "bank_code", e.Err.BankCode, "bank_message", maskText(e.Err.BankMessage))
		if e.Err.Err != nil {
			attrs = append(attrs, "cause", e.Err.Err.Error())
		}
		message += " failed"
		switch {
		case e.Err.Status == StatusUnknown:
			level = slog.LevelError
		case e.Err.Code != Canceled && e.Err.Code != NotPaid && e.Err.Code != InProgress:
			level = slog.LevelWarn
		}
	}
	slog.Log(ctx, level, message, attrs...)

	if e.Operation == OpEligible {
		return
	}
	if p.config.Store {
		if err := store(ctx, e); err != nil {
			slog.ErrorContext(ctx, "pardakht: not stored", "error", err)
		}
	}
	if err := event.Dispatch(ctx, e); err != nil {
		slog.ErrorContext(ctx, "pardakht: a listener failed", "error", err)
	}
}
