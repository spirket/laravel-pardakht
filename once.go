package pardakht

import (
	"context"
	"errors"
	"log/slog"
	"time"

	"go.laravel.com/cache"
)

// rememberedFor is how long a refund or a payout is remembered.
const rememberedFor = 30 * 24 * time.Hour

// remembered is a refund or a payout that went to the gateway.
type remembered[T any] struct {
	Sent T
	// Answered is false until the gateway's answer comes, and stays so when the
	// answer was lost.
	Answered bool
}

// once sends money out, and never the same money twice: most gateways don't get
// the application's ID of a refund, so they can't know a repeat. A repeat gets the
// answer of the first, or [UnknownResult] when that was lost. It runs inside
// [locked].
//
// earlier looks where the cache has nothing, same tells whether a repeat is one,
// and send changes what.
func once[T any](ctx context.Context, key string, what *T, earlier func() (remembered[T], bool), same func(sent T) bool, send func() error) error {
	before, found, err := cache.Get[remembered[T]](ctx, key)
	if err != nil {
		slog.ErrorContext(ctx, "pardakht: no cache", "error", err)
	}
	if !found && earlier != nil {
		before, found = earlier()
	}
	if found {
		if !same(before.Sent) {
			return Fail(DuplicateOrder, "", "the ID was used before with another amount or receiver")
		}
		*what = before.Sent
		if !before.Answered {
			return Fail(UnknownResult, "", "it was sent before, and the answer was lost")
		}

		return nil
	}

	remember(ctx, key, *what, false)
	err = send()
	if err != nil && certain(err) {
		unremember(ctx, key)
	} else {
		remember(ctx, key, *what, err == nil)
	}

	return err
}

// certain reports whether the gateway surely did nothing.
func certain(err error) bool {
	e, ok := errors.AsType[*Error](err)

	return ok && e.Status != StatusUnknown && !e.uncertain() && e.Code != GatewayUnreachable && e.Code != DuplicateOrder && e.Code != InProgress
}

func remember[T any](ctx context.Context, key string, what T, answered bool) {
	if err := cache.Put(ctx, key, remembered[T]{what, answered}, rememberedFor); err != nil {
		slog.ErrorContext(ctx, "pardakht: not remembered", "error", err)
	}
}

func unremember(ctx context.Context, key string) {
	if err := cache.Forget(ctx, key); err != nil {
		slog.ErrorContext(ctx, "pardakht: not forgotten", "error", err)
	}
}

func refundKey(payment Payment, refund Refund) string {
	return cacheKey("refund", payment.Gateway, payment.Token, payment.ID, refund.ID)
}
