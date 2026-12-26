// Package pardakht takes payments through Iranian banks, payment facilitators,
// and buy now, pay later services. Every gateway takes the same [Order] and
// answers with the same [Payment], [Status], and [Error].
//
// List the gateways that the application uses in bootstrap/app.go:
//
//	Packages: []laravel.Package{
//		pardakht.New(zarinpal.New(), digipay.New(), torobpay.New()),
//	},
//
// Start a payment, save it with the order, and send the customer to the
// gateway. When the customer comes back, verify it:
//
//	payment, err := pardakht.Start(r, pardakht.Order{ID: "1001", Amount: pardakht.Toman(250_000), CallbackURL: url})
//	payment, err = pardakht.Verify(r, payment, pardakht.Callback(r))
//
// The money is the shop's only when Verify returns a nil error.
package pardakht
