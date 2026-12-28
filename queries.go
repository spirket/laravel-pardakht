package pardakht

import (
	"context"
	"log/slog"
	"slices"
	"sync"
	"time"
)

// Gateways returns the active accounts by priority, or the gateways of [New] in
// their order. When the accounts can't be read, it is empty and the log has why.
func Gateways(ctx context.Context) []Info {
	var all []Info
	for _, one := range from(ctx).listed(ctx).active() {
		all = append(all, one.info)
	}

	return all
}

func (p *Pardakht) listed(ctx context.Context) among {
	gateways := p.ask(ctx)
	if gateways.err != nil {
		slog.ErrorContext(ctx, "pardakht: no gateways", "error", gateways.err)
	}

	return gateways
}

// Choice is a gateway that takes an amount.
type Choice struct {
	Info
	// Note has the service's words for the customer, such as the installments.
	Note Eligibility `json:"note"`
}

// Available returns the gateways that take amount, for a checkout page. It
// asks the services that decide by themselves, all at once, and leaves out
// those that refuse or don't answer in 5 seconds. Of several accounts at one
// gateway, only the first that takes the amount is here.
func Available(ctx context.Context, amount Money) []Choice {
	ctx, cancel := context.WithTimeout(ctx, 5*time.Second)
	defer cancel()

	gateways := from(ctx).listed(ctx)
	all := slices.DeleteFunc(gateways.active(), func(one *opened) bool { return !one.info.takes(amount) })
	notes := make([]Eligibility, len(all))
	var wait sync.WaitGroup
	for i, one := range all {
		if _, asks := one.gateway.(EligibilityChecker); !asks {
			notes[i].Eligible = true
			continue
		}
		wait.Go(func() {
			payment := Payment{Gateway: one.info.Name, Amount: amount}
			_ = runAmong(ctx, gateways, OpEligible, &payment, nil, func(ctx context.Context, gateway EligibilityChecker, _ Info) (err error) {
				notes[i], err = gateway.Eligible(ctx, amount)

				return err
			})
		})
	}
	wait.Wait()

	var choices []Choice
	drivers := map[string]bool{}
	for i, one := range all {
		if notes[i].Eligible && !drivers[one.driver] {
			choices = append(choices, Choice{one.info, notes[i]})
			drivers[one.driver] = one.driver != ""
		}
	}

	return choices
}

// PaymentStatus asks the gateway where a payment stands, and changes nothing
// there. A paid payment that was not verified yet is still pending: only
// [Verify] makes the money certain.
func PaymentStatus(ctx context.Context, payment Payment) (Payment, error) {
	err := run(ctx, OpStatus, &payment, nil, func(ctx context.Context, gateway StatusChecker) (err error) {
		payment, err = gateway.PaymentStatus(ctx, payment)

		return err
	})

	return payment, err
}

// RefundStatus asks the gateway where a refund stands. After [RefundNotFound]
// the refund never arrived, and it is safe to send it again.
func RefundStatus(ctx context.Context, payment Payment, refund Refund) (Refund, error) {
	err := run(ctx, OpRefundStatus, &payment, &refund, func(ctx context.Context, gateway Refunder) (err error) {
		refund, err = gateway.RefundStatus(ctx, payment, refund)
		switch key := refundKey(payment, refund); {
		case CodeOf(err) == RefundNotFound || err == nil && refund.Status == StatusFailed:
			unremember(ctx, key) // it may go again
		case err == nil:
			remember(ctx, key, refund, true)
		}

		return err
	})

	return refund, err
}
