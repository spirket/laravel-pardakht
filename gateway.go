package pardakht

import (
	"context"
	"net/url"

	"go.laravel.com/config"
)

// Gateway is a bank or service that takes payments. It is small on purpose:
// what only some gateways do is in the interfaces below, and an action that a
// gateway doesn't have fails with [Unsupported] before anything is sent.
//
// A gateway only talks to its bank. Locks, logs, events, and statuses after an
// error are the same for all, and the actions add them.
type Gateway interface {
	// Info returns the gateway's name and limits.
	Info() Info
	// Configure reads the settings that the application didn't give in code.
	Configure(env *config.Env) error
	// Start registers the payment and returns where the customer pays.
	Start(ctx context.Context, order Order) (Payment, error)
	// Verify asks for the money. callback is nil when the customer never came
	// back.
	Verify(ctx context.Context, payment Payment, callback url.Values) (Payment, error)
}

// What some gateways do. The actions and queries of the same name tell more.
type (
	// Settler is a gateway whose verified payments need [Settle].
	Settler interface {
		Settle(ctx context.Context, payment Payment) (Payment, error)
	}
	// Reverser is a gateway with [Reverse].
	Reverser interface {
		Reverse(ctx context.Context, payment Payment) (Payment, error)
	}
	// Refunder is a gateway with [RefundPayment] and [RefundStatus].
	Refunder interface {
		Refund(ctx context.Context, payment Payment, refund Refund) (Refund, error)
		RefundStatus(ctx context.Context, payment Payment, refund Refund) (Refund, error)
	}
	// Deliverer is a gateway with [Deliver].
	Deliverer interface {
		Deliver(ctx context.Context, payment Payment, delivery Delivery) error
	}
	// Updater is a gateway with [Update].
	Updater interface {
		Update(ctx context.Context, payment Payment, order Order) (Payment, error)
	}
	// StatusChecker is a gateway with [PaymentStatus].
	StatusChecker interface {
		PaymentStatus(ctx context.Context, payment Payment) (Payment, error)
	}
	// EligibilityChecker is a gateway that [Available] asks about an amount.
	EligibilityChecker interface {
		Eligible(ctx context.Context, amount Money) (Eligibility, error)
	}
)

// Kind is what sort of service a gateway is.
type Kind string

// The kinds of gateways.
const (
	Bank        Kind = "bank"
	Facilitator Kind = "facilitator"
	PayLater    Kind = "pay_later"
	// Services is a company of which the application has settings for other
	// services, but none for payments.
	Services Kind = "services"
)

// Info is what a checkout page shows of a gateway.
type Info struct {
	Name  string `json:"name"`
	Title string `json:"title"` // in Persian
	Kind  Kind   `json:"kind"`
	// Min and Max are the amounts that the gateway takes. A zero is no limit
	// that its documentation tells.
	Min Money `json:"min"`
	Max Money `json:"max"`
	// Toman tells that the gateway counts in tomans, so it can't take an
	// amount whose rials don't end in a zero.
	Toman bool `json:"toman,omitzero"`
	// PayerChecks is what the gateway really enforces of an order's [Payer].
	PayerChecks []PayerCheck `json:"payer_checks,omitempty"`
	// HashesCards tells that [Verify] brings the SHA-256 of the card's number, so
	// allowed cards are always compared.
	HashesCards bool `json:"hashes_cards,omitzero"`
}

func (i Info) takes(amount Money) bool {
	if i.Kind == Services || i.Toman && amount.rials%10 != 0 {
		return false
	}

	return amount.rials >= i.Min.rials && (i.Max.rials == 0 || amount.rials <= i.Max.rials)
}

// Eligibility is whether a service takes an amount, and its words about it for
// the customer.
type Eligibility struct {
	Eligible    bool   `json:"eligible"`
	Title       string `json:"title,omitzero"`
	Description string `json:"description,omitzero"`
}
