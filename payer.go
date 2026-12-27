package pardakht

import (
	"cmp"
	"crypto/sha256"
	"encoding/hex"
	"regexp"
	"slices"
	"strings"
)

// Payer is who must pay, when that matters: the owner of a national code or of a
// mobile number, or anyone with one of the allowed cards. Each gateway gets what
// it has a field for, and [Info] tells what it really enforces.
type Payer struct {
	NationalCode string
	Mobile       string // 09123456789
	// Cards are the whole numbers of the cards that may pay.
	Cards []string
}

// PayerCheck is what a gateway can make sure of before it takes the money.
type PayerCheck string

// The checks of the payer.
const (
	// PayerNationalCode is a card of the person with this national code.
	PayerNationalCode PayerCheck = "national_code"
	// PayerMobile is a card of the owner of this mobile number.
	PayerMobile PayerCheck = "mobile"
	// PayerCard is that only one card can pay. With more allowed cards, the
	// gateway isn't told.
	PayerCard PayerCheck = "card"
	// PayerCards is that only the allowed cards can pay, however many.
	PayerCards PayerCheck = "cards"
)

// PayerMatch is whether the order's payer is who paid.
type PayerMatch string

// The answers of [Verify] about the payer. It is empty for an order without one.
const (
	PayerYes PayerMatch = "yes"
	PayerNo  PayerMatch = "no"
	// PayerUnknown is when nothing proves it, and nothing speaks against it.
	PayerUnknown PayerMatch = "unknown"
)

// ExpectedPayer is what [Verify] compares. It never has the national code or a
// whole card.
type ExpectedPayer struct {
	// Enforced is what the gateway makes sure of for this payment.
	Enforced []PayerCheck `json:"enforced"`
	// Cards has the allowed cards by the SHA-256 of their numbers, with the
	// middle digits hidden.
	Cards map[string]string `json:"cards,omitempty"`
}

// Card returns the only card that may pay, or nothing when there are none or
// more.
func (p Payer) Card() string {
	if len(p.Cards) != 1 {
		return ""
	}

	return p.Cards[0]
}

func (p Payer) empty() bool { return p.NationalCode == "" && p.Mobile == "" && len(p.Cards) == 0 }

var mobileForm = regexp.MustCompile(`^09\d{9}$`)

// clean returns the payer without what people write between the digits of a card,
// and whether its numbers have the right form.
func (p Payer) clean() (Payer, bool) {
	cards := make([]string, 0, len(p.Cards))
	for _, card := range p.Cards {
		card = spaces.Replace(card)
		if !cardForm.MatchString(card) {
			return p, false
		}
		if !slices.Contains(cards, card) {
			cards = append(cards, card)
		}
	}
	p.Cards = cards

	return p, (p.NationalCode == "" || tenForm.MatchString(p.NationalCode)) && (p.Mobile == "" || mobileForm.MatchString(p.Mobile))
}

// expected returns what the payment keeps of the payer.
func (p Payer) expected(info Info) *ExpectedPayer {
	if p.empty() {
		return nil
	}
	expected := &ExpectedPayer{Enforced: info.Enforces(p), Cards: map[string]string{}}
	for _, card := range p.Cards {
		hash := sha256.Sum256([]byte(card))
		expected.Cards[strings.ToUpper(hex.EncodeToString(hash[:]))] = card[:6] + "******" + card[12:]
	}

	return expected
}

var (
	hashForm = regexp.MustCompile(`^[0-9A-F]{64}$`)
	// maskedForm finds the start and the end of a card, however the gateway hides
	// the middle.
	maskedForm = regexp.MustCompile(`^(\d{6})\d*[^\d]+\d*(\d{4})$`)
)

// matchPayer compares who paid with the order's payer.
func (p *Payment) matchPayer(info Info) {
	if p.CardHash = strings.ToUpper(p.CardHash); !hashForm.MatchString(p.CardHash) {
		p.CardHash = ""
	}
	if p.Payer == nil {
		return
	}
	p.PayerMatched = PayerUnknown
	if len(p.Payer.Enforced) > 0 {
		p.PayerMatched = PayerYes
	}
	if len(p.Payer.Cards) == 0 {
		return
	}
	if p.Payer.Cards[p.CardHash] != "" {
		p.PayerMatched = PayerYes
		return
	}
	// The start and the end of the card are enough for a no, but not for a yes.
	another := p.CardHash != "" && info.HashesCards
	if ends := maskedForm.FindStringSubmatch(spaces.Replace(p.Card)); ends != nil {
		another = true
		for _, card := range p.Payer.Cards {
			if card == ends[1]+"******"+ends[2] {
				another = p.CardHash != "" && info.HashesCards
			}
		}
	}
	if another {
		p.PayerMatched = PayerNo
	}
}

// Enforces returns what the gateway makes sure of for this payer. A part that is
// not in the list goes to the gateway at most as a hint.
func (i Info) Enforces(payer Payer) []PayerCheck {
	enforced := []PayerCheck{}
	for _, check := range i.PayerChecks {
		if check == PayerNationalCode && payer.NationalCode != "" || check == PayerMobile && payer.Mobile != "" ||
			check == PayerCard && payer.Card() != "" || check == PayerCards && len(payer.Cards) > 0 {
			enforced = append(enforced, check)
		}
	}

	return enforced
}

// Mobile returns the payer's mobile number, or the buyer's.
func (o Order) Mobile() string { return cmp.Or(o.Payer.Mobile, o.Customer.Mobile) }
