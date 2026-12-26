package pardakht

import (
	"context"
	"sync"
	"time"
)

// Gateways returns the gateways of the application, in the order of [New].
func Gateways(ctx context.Context) []Info {
	var all []Info
	for _, gateway := range from(ctx).gateways {
		all = append(all, gateway.Info())
	}

	return all
}

// Choice is a gateway that takes an amount.
type Choice struct {
	Info
	// Note has the service's words for the customer, such as the installments.
	Note Eligibility `json:"note"`
}

// Available returns the gateways that take amount, for a checkout page. It
// asks the services that decide by themselves, all at once, and leaves out
// those that refuse or don't answer in 5 seconds.
func Available(ctx context.Context, amount Money) []Choice {
	ctx, cancel := context.WithTimeout(ctx, 5*time.Second)
	defer cancel()

	all := from(ctx).gateways
	notes := make([]Eligibility, len(all))
	var wait sync.WaitGroup
	for i, gateway := range all {
		if !gateway.Info().takes(amount) {
			continue
		}
		if _, asks := gateway.(EligibilityChecker); !asks {
			notes[i].Eligible = true
			continue
		}
		wait.Go(func() {
			payment := Payment{Gateway: gateway.Info().Name, Amount: amount}
			_ = run(ctx, OpEligible, &payment, nil, func(ctx context.Context, gateway EligibilityChecker) (err error) {
				notes[i], err = gateway.Eligible(ctx, amount)

				return err
			})
		})
	}
	wait.Wait()

	var choices []Choice
	for i, gateway := range all {
		if notes[i].Eligible {
			choices = append(choices, Choice{gateway.Info(), notes[i]})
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

		return err
	})

	return refund, err
}
