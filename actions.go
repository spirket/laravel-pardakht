package pardakht

import (
	"context"
	"net/url"
	"time"

	"log/slog"

	"go.laravel.com/cache"
	"go.laravel.com/web"
)

// Start registers a payment at the order's gateway. Save the payment before
// you send the customer to it with [Redirect].
//
// An order without a Gateway goes to the first one that takes its amount: the
// default gateway, or the first account by priority. When it fails and the order
// has a Fallback, Start tries those gateways. The payment tells which one took
// it, and the error is the last gateway's.
func Start(ctx context.Context, order Order) (Payment, error) {
	ctx = steady(ctx, OpStart)
	gateways := from(ctx).ask(ctx)

	var payment Payment
	var err error
	for _, name := range append([]string{order.Gateway}, order.Fallback...) {
		payment = Payment{ID: order.ID, Gateway: name, Status: StatusPending, Amount: order.Amount}
		err = runAmong(ctx, gateways, OpStart, &payment, nil, func(ctx context.Context, gateway Gateway, info Info) error {
			if err := order.check(); err != nil {
				return err
			}
			if info.Kind == Services {
				return Fail(Unsupported, "", "the gateway has no settings for payments")
			}
			if !info.takes(order.Amount) {
				return Fail(AmountOutOfRange, "", "")
			}
			order.Gateway = info.Name
			order.Payer, _ = order.Payer.clean()
			started, err := gateway.Start(ctx, order)
			if err != nil {
				return err
			}
			if started.Token == "" || started.RedirectURL == "" {
				return Fail(UnknownError, "", "the gateway's answer has no payment")
			}
			started.ID, started.Gateway, started.Status, started.Amount = payment.ID, payment.Gateway, payment.Status, payment.Amount
			started.Payer = order.Payer.expected(info)
			payment = started

			return nil
		})
		if err == nil {
			break
		}
	}

	return payment, err
}

// Redirect sends the customer to the gateway, for an application whose pages
// come from the server. A front end of your own can do it with RedirectURL and
// RedirectFields of the payment instead: it opens the URL, or posts the fields
// there in a form when there are any.
func Redirect(payment Payment) *web.Response {
	if len(payment.RedirectFields) == 0 {
		return web.Redirect(payment.RedirectURL)
	}

	return redirectForm(payment)
}

// Callback returns what the gateway sent with the customer, from the query and
// the form.
func Callback(r *web.Request) url.Values {
	if err := r.ParseForm(); err != nil {
		return url.Values{}
	}

	return r.Form
}

// Verify asks the gateway for the money after the customer comes back. The
// money is certain only when the error is nil. Give it the payment as you
// saved it when it started, never an amount from the callback.
//
// It is safe to call again. A payment that is already verified comes back with
// AlreadyVerified, and two calls at once wait for each other. When the status
// is [StatusUnknown], call it again from a job, with a nil callback when you
// no longer have it.
//
// For an order with a Payer, look at PayerMatched too. [PayerNo] is a paid
// payment whose money came from someone else, so give it back with [Reverse] or
// [RefundPayment].
func Verify(ctx context.Context, payment Payment, callback url.Values) (Payment, error) {
	if payment.Paid() {
		payment.AlreadyVerified = true

		return payment, nil
	}
	ctx = steady(ctx, OpVerify)
	err := runAmong(ctx, from(ctx).ask(ctx), OpVerify, &payment, nil, func(ctx context.Context, gateway Gateway, info Info) error {
		slog.InfoContext(ctx, "pardakht: callback", "callback", maskForm(callback))
		if payment.Status == StatusReversed || payment.Token == "" {
			return Fail(InvalidState, "", "the payment can't be verified")
		}

		key := cacheKey("verified", payment.Gateway, payment.Token)
		if done, ok, _ := cache.Get[Payment](ctx, key); ok && done.ID == payment.ID && done.Amount == payment.Amount {
			payment = done
			payment.AlreadyVerified = true

			return nil
		}
		verified, err := gateway.Verify(ctx, payment, callback)
		payment = verified
		if err != nil {
			return err
		}
		payment.matchPayer(info)
		if err := cache.Put(ctx, key, payment, 24*time.Hour); err != nil {
			slog.ErrorContext(ctx, "pardakht: not cached", "error", err)
		}

		return nil
	})

	return payment, err
}

// Settle takes a verified payment to the shop's account. Gateways that settle
// by themselves have nothing to do here, so call it after every [Verify].
func Settle(ctx context.Context, payment Payment) (Payment, error) {
	if payment.Status == StatusPaid {
		return payment, nil
	}
	err := run(ctx, OpSettle, &payment, nil, func(ctx context.Context, gateway Settler) (err error) {
		payment, err = gateway.Settle(ctx, payment)

		return err
	})

	return payment, err
}

// Reverse undoes a whole payment before the bank settles it, which most
// gateways allow only for some minutes.
func Reverse(ctx context.Context, payment Payment) (Payment, error) {
	err := run(ctx, OpReverse, &payment, nil, func(ctx context.Context, gateway Reverser) (err error) {
		payment, err = gateway.Reverse(ctx, payment)
		forget(ctx, payment)

		return err
	})

	return payment, err
}

// RefundPayment gives back all or a part of a payment. A refund takes time at
// most gateways: it stays [StatusRefundPending] until [RefundStatus] says
// otherwise.
//
// A refund is sent only once, and its ID says which one it is: a repeat gets the
// answer of the first. When that answer was lost, it is [StatusUnknown], and the
// refund goes again only after RefundStatus said [StatusFailed]. The package
// compares each refund with the payment's amount, but not the sum of several, so
// the application keeps that sum. Save the refund before you send it, too.
func RefundPayment(ctx context.Context, payment Payment, refund Refund) (Refund, error) {
	switch refund.Status {
	case "":
		refund.Status = StatusPending
	case StatusRefundPending, StatusRefunded:
		return refund, nil
	}
	err := run(ctx, OpRefund, &payment, &refund, func(ctx context.Context, gateway Refunder) error {
		switch {
		case refund.ID == "" || refund.Amount.rials <= 0:
			return Fail(InvalidRequest, "", "the refund needs an ID and an amount")
		case refund.Amount.rials > payment.Amount.rials:
			return Fail(RefundExceedsPayment, "", "")
		}

		return once(ctx, refundKey(payment, refund), &refund,
			func() (remembered[Refund], bool) { return from(ctx).storedRefund(ctx, payment, refund) },
			func(sent Refund) bool { return sent.Amount == refund.Amount },
			func() (err error) {
				refund, err = gateway.Refund(ctx, payment, refund)

				return err
			})
	})

	return refund, err
}

// Delivery is what the shop sent to the customer.
type Delivery struct {
	Invoice  string
	At       time.Time // now when it is zero
	Products []string
}

// Deliver tells the gateway that the customer has the goods. Some credit
// services pay the shop only after it.
func Deliver(ctx context.Context, payment Payment, delivery Delivery) error {
	if delivery.At.IsZero() {
		delivery.At = time.Now()
	}

	return run(ctx, OpDeliver, &payment, nil, func(ctx context.Context, gateway Deliverer) error {
		return gateway.Deliver(ctx, payment, delivery)
	})
}

// Update lowers a settled credit payment to a new order, after the customer
// sends some items back. The order has the items that are left.
func Update(ctx context.Context, payment Payment, order Order) (Payment, error) {
	err := run(ctx, OpUpdate, &payment, nil, func(ctx context.Context, gateway Updater) error {
		order.ID, order.CallbackURL = payment.ID, "-"
		if err := order.check(); err != nil {
			return err
		}
		updated, err := gateway.Update(ctx, payment, order)
		if err != nil {
			return err
		}
		payment = updated
		payment.Amount = order.Amount
		forget(ctx, payment)

		return nil
	})

	return payment, err
}

func forget(ctx context.Context, payment Payment) {
	if err := cache.Forget(ctx, cacheKey("verified", payment.Gateway, payment.Token)); err != nil {
		slog.ErrorContext(ctx, "pardakht: not forgotten", "error", err)
	}
}
