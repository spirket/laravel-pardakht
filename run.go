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
	OpAccount      Operation = "account"
	OpMatch        Operation = "match"
	OpIdentity     Operation = "identity"
	OpAddress      Operation = "address"
	OpPhotos       Operation = "photos"
	OpForeigner    Operation = "foreigner"
	OpCompany      Operation = "company"
	OpSigners      Operation = "signers"
	OpBalance      Operation = "balance"
	OpPayout       Operation = "payout"
	OpPayoutStatus Operation = "payout_status"
	OpCancelPayout Operation = "cancel_payout"
)

// continues reports whether the operation is of a payment or a payout that
// started, so an account that is turned off still does it.
func (o Operation) continues() bool {
	return slices.Contains([]Operation{
		OpVerify, OpSettle, OpReverse, OpRefund, OpDeliver, OpUpdate, OpStatus,
		OpRefundStatus, OpPayoutStatus, OpCancelPayout,
	}, o)
}

// changes reports whether the operation changes something at the gateway.
func (o Operation) changes() bool {
	return !slices.Contains([]Operation{
		OpStatus, OpRefundStatus, OpEligible, OpAccount, OpMatch, OpIdentity, OpAddress,
		OpPhotos, OpForeigner, OpCompany, OpSigners, OpBalance, OpPayoutStatus,
	}, o)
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
	ctx = steady(ctx, op)

	return runAmong(ctx, from(ctx).ask(ctx), op, payment, refund, func(ctx context.Context, gateway C, _ Info) error { return work(ctx, gateway) })
}

// runAmong is run for what asked for the accounts before. work gets the
// gateway's info with the limit of its account.
func runAmong[C any](ctx context.Context, a among, op Operation, payment *Payment, refund *Refund, work func(ctx context.Context, gateway C, info Info) error) error {
	p, started := from(ctx), time.Now()
	found, err := p.find(a, op, payment.Gateway, payment.Amount)
	if err == nil {
		payment.Gateway = found.info.Name
	}
	ctx = log.With(ctx, "payment_id", payment.ID, "gateway", payment.Gateway, "operation", string(op))
	e := reach(ctx, op, payment.Gateway, found, err, func(ctx context.Context, gateway C) error {
		if op.changes() {
			if payment.Token == "" { // it has not started
				return work(ctx, gateway, found.info)
			}

			return locked(ctx, p, cacheKey("lock", payment.Gateway, payment.Token), func() error { return work(ctx, gateway, found.info) })
		}

		return work(ctx, gateway, found.info)
	})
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
			if e.Code == PayerMismatch {
				payment.PayerMatched = PayerNo
			}
		}
	}
	p.record(ctx, Event{op, *payment, refund, e, time.Since(started)})
	if e != nil {
		return e
	}

	return nil
}

// steady returns a context for the operation. A customer who closes the browser
// must not stop a request that moves money.
func steady(ctx context.Context, op Operation) context.Context {
	if op.changes() {
		return context.WithoutCancel(ctx)
	}

	return ctx
}

// reach does work at the gateway that was found, when it can do the operation.
func reach[C any](ctx context.Context, op Operation, name string, found *opened, err error, work func(ctx context.Context, gateway C) error) *Error {
	if err != nil {
		return standard(err, op, name)
	}
	if able, ok := found.gateway.(C); ok {
		return standard(work(ctx, able), op, name)
	}

	return standard(Fail(Unsupported, "", ""), op, name)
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

// locked runs work while no other request changes the payment or the payout.
func locked(ctx context.Context, p *Pardakht, key string, work func() error) error {
	lock := cache.Lock(key, 6*p.config.Timeout)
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
	attrs := []any{"amount", e.Payment.Amount.Rial(), "status", e.Payment.Status, "tracking_code", e.Payment.TrackingCode, "duration_ms", e.Duration.Milliseconds()}
	if e.Refund != nil {
		attrs = append(attrs, "refund_id", e.Refund.ID, "refund_amount", e.Refund.Amount.Rial(), "refund_status", e.Refund.Status)
	}
	report(ctx, e.Operation, e.Err, attrs...)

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

// report logs how an operation ended.
func report(ctx context.Context, op Operation, e *Error, attrs ...any) {
	level, message := slog.LevelInfo, "pardakht: "+string(op)
	if e != nil {
		attrs = append(attrs, "error", e.Code, "bank_code", e.BankCode, "bank_message", maskText(e.BankMessage))
		if e.Err != nil {
			attrs = append(attrs, "cause", maskText(e.Err.Error()))
		}
		message += " failed"
		switch {
		case e.Status == StatusUnknown:
			level = slog.LevelError
		case e.Code != Canceled && e.Code != NotPaid && e.Code != InProgress:
			level = slog.LevelWarn
		}
	}
	slog.Log(ctx, level, message, attrs...)
}
