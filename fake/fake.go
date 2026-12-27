// Package fake is a gateway without a bank, for development and tests. The
// customer comes straight back, and the payment is paid by the order's payer.
package fake

import (
	"cmp"
	"context"
	"errors"
	"net/url"

	"go.laravel.com/config"

	pardakht "github.com/spirket/laravel-pardakht"
)

// Gateway pays without money. It refuses to start in production.
type Gateway struct {
	Name string
	// Fails is the code that every Verify fails with, to see how the
	// application handles it.
	Fails pardakht.Code
}

// New returns a gateway whose payments go well.
func New() *Gateway { return &Gateway{} }

// Info returns the name.
func (g *Gateway) Info() pardakht.Info {
	return pardakht.Info{Name: cmp.Or(g.Name, "fake"), Title: "درگاه آزمایشی", Kind: pardakht.Facilitator, PayerChecks: []pardakht.PayerCheck{pardakht.PayerNationalCode, pardakht.PayerMobile, pardakht.PayerCards}}
}

// Configure refuses production, where anyone could pay with it.
func (g *Gateway) Configure(env *config.Env) error {
	if env.String("APP_ENV", "production") == "production" {
		return errors.New("pardakht: the fake gateway is not for production")
	}

	return nil
}

// Start sends the customer to the callback.
func (g *Gateway) Start(_ context.Context, order pardakht.Order) (pardakht.Payment, error) {
	return pardakht.Payment{Token: "fake-" + order.ID, RedirectURL: order.CallbackURL}, nil
}

// Verify pays, or fails with Fails.
func (g *Gateway) Verify(_ context.Context, payment pardakht.Payment, _ url.Values) (pardakht.Payment, error) {
	if g.Fails != "" {
		return payment, pardakht.Fail(g.Fails, "", "")
	}
	payment.Status, payment.TrackingCode = pardakht.StatusPaid, "1"+payment.ID

	return payment, nil
}

// Settle has nothing to do.
func (g *Gateway) Settle(_ context.Context, payment pardakht.Payment) (pardakht.Payment, error) {
	payment.Status = pardakht.StatusPaid

	return payment, nil
}

// Refund gives the money back at once.
func (g *Gateway) Refund(_ context.Context, _ pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	refund.Status, refund.TrackingCode = pardakht.StatusRefunded, "2"+refund.ID

	return refund, nil
}

// RefundStatus says that the money is back.
func (g *Gateway) RefundStatus(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	return g.Refund(ctx, payment, refund)
}
