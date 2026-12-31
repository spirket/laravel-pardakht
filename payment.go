package pardakht

import (
	"slices"
	"strconv"
)

// Order is what the customer pays for.
type Order struct {
	// ID is the application's own id of this attempt to pay. Give each
	// attempt a new one, because most gateways refuse an id twice.
	ID     string
	Amount Money
	// CallbackURL is where the gateway sends the customer back.
	CallbackURL string
	Description string

	// Gateway is the name of the gateway to pay through, or of an account. It is
	// the default gateway when it is empty.
	Gateway string
	// Fallback has the gateways to try, in order, when the payment can't start
	// at Gateway. A payment that has started never moves to another gateway.
	Fallback []string

	Customer Customer
	// Payer is who must pay, for a shop that has to know whose money it is.
	Payer Payer

	// Items, Discount, Tax, and Shipping are what buy now, pay later services
	// ask for. With items, Amount must be their total plus Tax and Shipping
	// less Discount.
	Items    []Item
	Discount Money
	Tax      Money
	Shipping Money

	// Extra has fields that only one gateway knows. They are added to its
	// request, or replace the field that has the same name.
	Extra map[string]any
}

// Customer is who pays. Only some gateways need more than the mobile number.
type Customer struct {
	Name       string
	Mobile     string // 09123456789
	Email      string
	Province   string
	City       string
	Address    string
	PostalCode string
}

// Item is one line of an order.
type Item struct {
	ID       string
	Name     string
	Category string
	Brand    string
	Kind     ItemKind
	Price    Money // of one
	Count    int
}

// ItemKind is what sort of thing an [Item] is.
type ItemKind int

// The kinds of items. An item without a kind is durable.
const (
	Durable ItemKind = iota
	Consumable
	Service
	SemiDurable
)

func (o Order) check() error {
	_, valid := o.Payer.clean()
	switch {
	case o.ID == "":
		return Fail(InvalidRequest, "", "the order has no ID")
	case o.Amount.rials <= 0:
		return Fail(InvalidRequest, "", "the amount must be more than zero")
	case o.CallbackURL == "":
		return Fail(InvalidRequest, "", "the order has no CallbackURL")
	case !valid:
		return Fail(InvalidRequest, "", "the payer needs a national code of 10 digits, a mobile like 09121234567, and cards of 16 digits")
	case len(o.Items) > 0 && o.ItemsTotal().rials-o.Discount.rials != o.Amount.rials:
		return Fail(InvalidRequest, "", "the amount is not the total of the items, tax, and shipping less the discount")
	}

	return nil
}

// ItemsTotal returns the price of the items with tax and shipping, before the
// discount.
func (o Order) ItemsTotal() Money {
	total := o.Tax.rials + o.Shipping.rials
	for _, item := range o.Items {
		total += item.Price.rials * int64(item.Count)
	}

	return Money{total}
}

// Status is where a payment or a refund stands. It is the same for all
// gateways.
type Status string

// The statuses of payments and refunds.
const (
	// StatusPending waits for the customer or for [Verify].
	StatusPending Status = "pending"
	// StatusVerified is money that is certain but still needs [Settle].
	StatusVerified Status = "verified"
	// StatusPaid is money that needs nothing more.
	StatusPaid Status = "paid"
	// StatusCanceled is a payment that the customer left.
	StatusCanceled Status = "canceled"
	// StatusFailed is a payment or refund that did not happen.
	StatusFailed Status = "failed"
	// StatusUnknown is a payment or refund whose answer was lost. Ask again,
	// and tell the customer neither yes nor no.
	StatusUnknown Status = "unknown"
	// StatusReversed is a payment that was undone before the bank settled it.
	StatusReversed Status = "reversed"
	// StatusRefundPending is a refund that the gateway took but has not done.
	StatusRefundPending Status = "refund_pending"
	// StatusRefunded is money that went back to the customer.
	StatusRefunded Status = "refunded"
)

// Payment is one payment, whatever its gateway is. Save it when it starts and
// after each change, for example as a JSON column, and give it back to the
// next action.
type Payment struct {
	ID      string `json:"id"`
	Gateway string `json:"gateway"`
	Status  Status `json:"status"`
	Amount  Money  `json:"amount"`
	// Token is the gateway's name for the payment before it is paid.
	Token string `json:"token,omitzero"`
	// TrackingCode is the gateway's number for the paid payment, which the
	// customer gives to support.
	TrackingCode string `json:"tracking_code,omitzero"`
	// Reference is the bank's own number, where the gateway tells it.
	Reference string `json:"reference,omitzero"`
	// Card is the customer's card, with the middle digits hidden.
	Card string `json:"card,omitzero"`
	// CardHash is the SHA-256 of the card's number in capital hex, where the
	// gateway tells it.
	CardHash string `json:"card_hash,omitzero"`
	// PayerMatched tells whether the order's payer paid. [Verify] sets it, and it
	// is empty for an order without a payer.
	PayerMatched PayerMatch `json:"payer_matched,omitzero"`
	// Payer is what [Verify] compares.
	Payer *ExpectedPayer `json:"payer,omitzero"`
	// Meta has what the gateway needs in later requests.
	Meta map[string]string `json:"meta,omitzero"`

	// RedirectURL is where the customer pays. When RedirectFields has fields,
	// the browser must post them there. [Redirect] does either, and so can a front
	// end of your own.
	RedirectURL    string            `json:"redirect_url,omitzero"`
	RedirectFields map[string]string `json:"redirect_fields,omitzero"`

	// AlreadyVerified tells that an earlier call verified the payment. Whether
	// the order was delivered after it is something only the order knows.
	AlreadyVerified bool `json:"already_verified,omitzero"`
}

// Paid reports whether the money is certain.
func (p Payment) Paid() bool {
	return slices.Contains([]Status{StatusVerified, StatusPaid}, p.Status)
}

// Costs returns an error when the gateway has the payment with another amount. It
// is for a [Gateway] that tells the amount before it takes the money, and taken
// says that an earlier verify took it. An answer without an amount doesn't tell
// that the payment failed.
func (p Payment) Costs(amount Money, taken bool) error {
	switch {
	case amount.rials <= 0:
		return Fail(UnknownError, "", "the answer has no amount")
	case taken:
		return p.Took(amount)
	case amount != p.Amount:
		return Fail(AmountMismatch, "", "the payment is of "+strconv.FormatInt(amount.rials, 10))
	}

	return nil
}

// Took returns an error when the gateway took another amount than the
// payment's. It is for a [Gateway] that tells the amount only after it took the
// money: that needs a person to look, so the payment is neither paid nor failed.
func (p Payment) Took(amount Money) error {
	if amount == p.Amount {
		return nil
	}

	return &Error{Code: AmountMismatch, Status: StatusUnknown, BankMessage: "the gateway took " + amount.String()}
}

// Refund is money on its way back to the customer. Save it like a [Payment].
type Refund struct {
	// ID is the application's own id of the refund. Give each refund a new one,
	// and send the same refund again only with the same id: that is how the
	// package knows that it was sent before.
	ID     string `json:"id"`
	Amount Money  `json:"amount"`
	Reason string `json:"reason,omitzero"`

	Status       Status `json:"status"`
	TrackingCode string `json:"tracking_code,omitzero"`
}
