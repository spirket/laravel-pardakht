package pardakht

import (
	"cmp"
	"context"
	"log/slog"
	"regexp"
	"strings"
	"time"

	"go.laravel.com/event"
	"go.laravel.com/log"
)

// What the companies behind some gateways do besides taking payments. The
// actions and queries of the same names tell more.
type (
	// Inquirer is a gateway with [AccountOf], [Match], [IdentityOf], and
	// [AddressOf].
	Inquirer interface {
		AccountOf(ctx context.Context, cardOrIBAN string) (Account, error)
		Match(ctx context.Context, person Person) (Matching, error)
		IdentityOf(ctx context.Context, nationalCode, birthDate string) (Identity, error)
		AddressOf(ctx context.Context, postalCode string) (Address, error)
	}
	// Registrar is a gateway with [ForeignerOf], [CompanyOf], and [SignersOf].
	Registrar interface {
		ForeignerOf(ctx context.Context, fida string) (Foreigner, error)
		CompanyOf(ctx context.Context, nationalID string) (Company, error)
		SignersOf(ctx context.Context, nationalID string) (Signers, error)
	}
	// Photographer is a gateway with [PhotosOf].
	Photographer interface {
		PhotosOf(ctx context.Context, nationalCode, birthDate string) (Photos, error)
	}
	// PayoutSender is a gateway with [SendPayout], [PayoutStatus], and [BalanceOf].
	PayoutSender interface {
		SendPayout(ctx context.Context, payout Payout) (Payout, error)
		PayoutStatus(ctx context.Context, payout Payout) (Payout, error)
		Balance(ctx context.Context) (Money, error)
	}
	// PayoutCanceler is a gateway with [CancelPayout].
	PayoutCanceler interface {
		CancelPayout(ctx context.Context, payout Payout) (Payout, error)
	}
)

// Account is a bank account.
type Account struct {
	IBAN string `json:"iban"`
	// BankCode is the bank's part of the IBAN, such as 012. It is the same
	// whatever the gateway is, and Bank is the bank as the gateway names it.
	BankCode string   `json:"bank_code"`
	Bank     string   `json:"bank"`
	Number   string   `json:"number"`
	Owners   []string `json:"owners"`
	// State is empty when the gateway doesn't tell it.
	State AccountState `json:"state"`
}

// AccountState is whether an account takes money.
type AccountState string

// The states of accounts.
const (
	AccountActive  AccountState = "active"
	AccountBlocked AccountState = "blocked"
	AccountIdle    AccountState = "idle"
)

var (
	ibanForm    = regexp.MustCompile(`^IR\d{24}$`)
	cardForm    = regexp.MustCompile(`^\d{16}$`)
	tenForm     = regexp.MustCompile(`^\d{10}$`)
	dateForm    = regexp.MustCompile(`^1[34]\d{6}$`)
	fidaForm    = regexp.MustCompile(`^\d{6,16}$`)
	companyForm = regexp.MustCompile(`^\d{11}$`)
	spaces      = strings.NewReplacer(" ", "", "-", "", "/", "")
)

// AccountOf finds the account of a card or an IBAN, and whose it is. The
// company takes a fee for each inquiry, also when it finds nothing.
func AccountOf(ctx context.Context, gateway, cardOrIBAN string) (Account, error) {
	cardOrIBAN = strings.ToUpper(spaces.Replace(cardOrIBAN))

	return inquire(ctx, OpAccount, gateway, ibanForm.MatchString(cardOrIBAN) || cardForm.MatchString(cardOrIBAN), func(ctx context.Context, gateway Inquirer) (Account, error) {
		account, err := gateway.AccountOf(ctx, cardOrIBAN)
		if ibanForm.MatchString(account.IBAN) {
			account.BankCode = account.IBAN[4:7]
		}

		return account, err
	})
}

// Person has what [Match] compares. Set only what must belong together.
type Person struct {
	NationalCode string
	Mobile       string // 09123456789
	Card         string
	IBAN         string
	BirthDate    string // in the Iranian calendar: 1370-01-31
	FirstName    string
	LastName     string
	CompanyID    string // the national ID of a company, which has 11 digits
}

// Given returns the names of the fields that are set, in the order of the
// struct, such as "national_code,mobile". A [Gateway] chooses its service by it.
func (p Person) Given() string {
	var given []string
	for _, field := range [][2]string{
		{"national_code", p.NationalCode}, {"mobile", p.Mobile}, {"card", p.Card}, {"iban", p.IBAN},
		{"birth_date", p.BirthDate}, {"first_name", p.FirstName}, {"last_name", p.LastName},
		{"company_id", p.CompanyID},
	} {
		if field[1] != "" {
			given = append(given, field[0])
		}
	}

	return strings.Join(given, ",")
}

// Matching is the answer of [Match].
type Matching struct {
	Matched bool `json:"matched"`
	// Similarity is how much the names are like the registered ones, from 0 to
	// 100, when a name was compared. They match from 80.
	Similarity int `json:"similarity"`
}

// SimilarEnough is the least similarity of names that match.
const SimilarEnough = 80

// Match asks whether what person has belongs to one person: a national code
// and the owner of a mobile number, a card, or an IBAN, or a name. A company
// has a national ID in the place of the code. A gateway has only some of these pairs, and the others are [Unsupported].
func Match(ctx context.Context, gateway string, person Person) (Matching, error) {
	person.Card, person.IBAN, person.BirthDate = spaces.Replace(person.Card), strings.ToUpper(spaces.Replace(person.IBAN)), spaces.Replace(person.BirthDate)
	valid := (person.NationalCode == "" || tenForm.MatchString(person.NationalCode)) &&
		(person.Card == "" || cardForm.MatchString(person.Card)) &&
		(person.IBAN == "" || ibanForm.MatchString(person.IBAN)) &&
		(person.BirthDate == "" || dateForm.MatchString(person.BirthDate)) &&
		(person.CompanyID == "" || companyForm.MatchString(person.CompanyID))

	return inquire(ctx, OpMatch, gateway, valid, func(ctx context.Context, gateway Inquirer) (Matching, error) {
		return gateway.Match(ctx, person)
	})
}

// Identity is who the civil registry has under a national code.
type Identity struct {
	FirstName  string `json:"first_name"`
	LastName   string `json:"last_name"`
	FatherName string `json:"father_name"`
	Gender     string `json:"gender"` // male, female, or empty
	Alive      bool   `json:"alive"`
}

// IdentityOf finds who has a national code and a birth date, which is in the
// Iranian calendar: 1370-01-31.
func IdentityOf(ctx context.Context, gateway, nationalCode, birthDate string) (Identity, error) {
	birthDate = spaces.Replace(birthDate)

	return inquire(ctx, OpIdentity, gateway, tenForm.MatchString(nationalCode) && dateForm.MatchString(birthDate), func(ctx context.Context, gateway Inquirer) (Identity, error) {
		return gateway.IdentityOf(ctx, nationalCode, birthDate)
	})
}

// Photos are the photos of a person as data URLs, such as
// "data:image/jpeg;base64,...". One that the registry doesn't have is empty.
type Photos struct {
	Card        string `json:"card"`        // of the national card
	Certificate string `json:"certificate"` // of the birth certificate
}

// PhotosOf finds the photos of who has a national code and a birth date. It is
// [NotFound] when the registry has none.
func PhotosOf(ctx context.Context, gateway, nationalCode, birthDate string) (Photos, error) {
	birthDate = spaces.Replace(birthDate)

	return inquire(ctx, OpPhotos, gateway, tenForm.MatchString(nationalCode) && dateForm.MatchString(birthDate), func(ctx context.Context, gateway Photographer) (Photos, error) {
		return gateway.PhotosOf(ctx, nationalCode, birthDate)
	})
}

// Foreigner is who has a FIDA code, the number of foreigners in Iran.
type Foreigner struct {
	FirstName   string `json:"first_name"`
	LastName    string `json:"last_name"`
	FatherName  string `json:"father_name"`
	BirthDate   string `json:"birth_date"` // as the gateway writes it
	Gender      string `json:"gender"`     // male, female, or empty
	Nationality string `json:"nationality"`
	Province    string `json:"province"`
}

// ForeignerOf finds who has a FIDA code.
func ForeignerOf(ctx context.Context, gateway, fida string) (Foreigner, error) {
	fida = spaces.Replace(fida)

	return inquire(ctx, OpForeigner, gateway, fidaForm.MatchString(fida), func(ctx context.Context, gateway Registrar) (Foreigner, error) {
		return gateway.ForeignerOf(ctx, fida)
	})
}

// Company is what the companies' registry has under a national ID.
type Company struct {
	NationalID     string `json:"national_id"`
	Name           string `json:"name"`
	Type           string `json:"type"`
	RegisterNumber string `json:"register_number"`
	RegisterDate   string `json:"register_date"` // as the gateway writes it
	PostalCode     string `json:"postal_code"`
	Address        string `json:"address"`
}

// CompanyOf finds the company of a national ID, which has 11 digits.
func CompanyOf(ctx context.Context, gateway, nationalID string) (Company, error) {
	return inquire(ctx, OpCompany, gateway, companyForm.MatchString(nationalID), func(ctx context.Context, gateway Registrar) (Company, error) {
		return gateway.CompanyOf(ctx, nationalID)
	})
}

// Signers tells whose signatures bind a company.
type Signers struct {
	// Rule is the text of the registry, such as "two of the board's members".
	Rule    string   `json:"rule"`
	Members []Member `json:"members"`
}

// Member is one of a company's board. The dates are as the gateway writes them.
type Member struct {
	Name         string `json:"name"`
	NationalCode string `json:"national_code"` // empty when the gateway doesn't tell it
	Position     string `json:"position"`
	StartDate    string `json:"start_date"`
	EndDate      string `json:"end_date"`
}

// SignersOf finds who signs for a company, and its board. A member's time can be
// over, so look at EndDate.
func SignersOf(ctx context.Context, gateway, nationalID string) (Signers, error) {
	return inquire(ctx, OpSigners, gateway, companyForm.MatchString(nationalID), func(ctx context.Context, gateway Registrar) (Signers, error) {
		return gateway.SignersOf(ctx, nationalID)
	})
}

// Address is where a postal code is.
type Address struct {
	Province string `json:"province"`
	City     string `json:"city"`
	Text     string `json:"text"` // the rest
}

// AddressOf finds the address of a postal code.
func AddressOf(ctx context.Context, gateway, postalCode string) (Address, error) {
	postalCode = spaces.Replace(postalCode)

	return inquire(ctx, OpAddress, gateway, tenForm.MatchString(postalCode), func(ctx context.Context, gateway Inquirer) (Address, error) {
		return gateway.AddressOf(ctx, postalCode)
	})
}

// BalanceOf returns the money that payouts can use.
func BalanceOf(ctx context.Context, gateway string) (Money, error) {
	return inquire(ctx, OpBalance, gateway, true, func(ctx context.Context, gateway PayoutSender) (Money, error) { return gateway.Balance(ctx) })
}

// inquire asks a gateway something that no payment has a part in. It is logged
// without what was asked and answered, because that tells who a person is.
func inquire[C, T any](ctx context.Context, op Operation, gateway string, valid bool, ask func(ctx context.Context, gateway C) (T, error)) (T, error) {
	p, started := from(ctx), time.Now()
	found, err := p.find(p.ask(ctx), op, gateway, Money{})
	if err == nil {
		gateway = found.info.Name
	}
	ctx = log.With(ctx, "gateway", gateway, "operation", string(op))
	var answer T
	e := reach(ctx, op, gateway, found, err, func(ctx context.Context, gateway C) (err error) {
		if !valid {
			return Fail(InvalidRequest, "", "a number or date doesn't have the right form")
		}
		answer, err = ask(ctx, gateway)

		return err
	})
	report(ctx, op, e, "duration_ms", time.Since(started).Milliseconds())
	if e != nil {
		return answer, e
	}

	return answer, nil
}

// Payout is money from the shop's account to someone's IBAN. Save it before
// you send it and after each change, like a [Payment].
type Payout struct {
	// ID is the application's own id of the payout. Never use one twice, also
	// not after a payout that failed.
	ID      string `json:"id"`
	Gateway string `json:"gateway"`
	Amount  Money  `json:"amount"`
	IBAN    string `json:"iban"`
	// Reason is the gateway's code for what the money is for. Vandar needs one.
	Reason      string `json:"reason,omitzero"`
	Description string `json:"description,omitzero"`
	// Extra is like an [Order]'s. It is not saved.
	Extra map[string]any `json:"-"`

	Status Status `json:"status"`
	// TrackingCode is the gateway's number for the payout.
	TrackingCode string `json:"tracking_code,omitzero"`
	// Reference is the bank's number, which the receiver can follow.
	Reference string `json:"reference,omitzero"`
}

// PayoutEvent tells the application's listeners that an operation of a payout
// ended, well or not. Payouts are not in the package's tables.
type PayoutEvent struct {
	Operation Operation
	Payout    Payout
	Err       *Error // nil when it went well
	Duration  time.Duration
}

// SendPayout sends money to an IBAN. Banks move it in cycles, so it stays
// [StatusPending] until [PayoutStatus] says otherwise.
//
// A payout is sent only once. When its answer was lost it is [StatusUnknown]:
// ask PayoutStatus, and send a payout with a new ID only after that one says
// [StatusFailed] or [StatusCanceled]. A repeat with the same ID gets the answer of
// the first.
func SendPayout(ctx context.Context, payout Payout) (Payout, error) {
	payout.Status = cmp.Or(payout.Status, StatusPending)
	payout.IBAN = strings.ToUpper(spaces.Replace(payout.IBAN))

	return runPayout(ctx, OpPayout, payout, func(ctx context.Context, gateway PayoutSender, payout Payout) (Payout, error) {
		switch {
		case payout.Status != StatusPending || payout.TrackingCode != "":
			return payout, &Error{Code: InvalidState, Status: payout.Status, BankMessage: "the payout was sent before"}
		case payout.ID == "" || payout.Amount.rials <= 0 || !ibanForm.MatchString(payout.IBAN):
			return payout, Fail(InvalidRequest, "", "the payout needs an ID, an amount, and an IBAN")
		}
		err := locked(ctx, from(ctx), cacheKey("lock payout", payout.Gateway, payout.ID), func() error {
			return once(ctx, cacheKey("payout", payout.Gateway, payout.ID), &payout, nil,
				func(sent Payout) bool { return sent.Amount == payout.Amount && sent.IBAN == payout.IBAN },
				func() (err error) {
					payout, err = gateway.SendPayout(ctx, payout)

					return err
				})
		})

		return payout, err
	})
}

// PayoutStatus asks where a payout stands. A bank can also send a paid one
// back, for example when the account is closed, and then it is failed.
func PayoutStatus(ctx context.Context, payout Payout) (Payout, error) {
	return runPayout(ctx, OpPayoutStatus, payout, func(ctx context.Context, gateway PayoutSender, payout Payout) (Payout, error) {
		return gateway.PayoutStatus(ctx, payout)
	})
}

// CancelPayout takes back a payout that the bank didn't start yet.
func CancelPayout(ctx context.Context, payout Payout) (Payout, error) {
	return runPayout(ctx, OpCancelPayout, payout, func(ctx context.Context, gateway PayoutCanceler, payout Payout) (Payout, error) {
		return gateway.CancelPayout(ctx, payout)
	})
}

func runPayout[C any](ctx context.Context, op Operation, payout Payout, work func(ctx context.Context, gateway C, payout Payout) (Payout, error)) (Payout, error) {
	p, started := from(ctx), time.Now()
	ctx = steady(ctx, op)
	found, err := p.find(p.ask(ctx), op, payout.Gateway, payout.Amount)
	if err == nil {
		payout.Gateway = found.info.Name
	}
	ctx = log.With(ctx, "payout_id", payout.ID, "gateway", payout.Gateway, "operation", string(op))
	e := reach(ctx, op, payout.Gateway, found, err, func(ctx context.Context, gateway C) (err error) {
		payout, err = work(ctx, gateway, payout)

		return err
	})
	if e != nil {
		if e.Status == "" {
			e.Status = e.payoutStatus(payout.Status)
		}
		payout.Status = e.Status
	}
	done := PayoutEvent{op, payout, e, time.Since(started)}
	report(ctx, op, e, "amount", payout.Amount.Rial(), "status", payout.Status, "tracking_code", payout.TrackingCode, "duration_ms", done.Duration.Milliseconds())
	if err := event.Dispatch(ctx, done); err != nil {
		slog.ErrorContext(ctx, "pardakht: a listener failed", "error", err)
	}
	if e != nil {
		return payout, e
	}

	return payout, nil
}

// Together returns where money stands that a [Gateway] moved in several parts,
// because banks have a limit for one transfer. When only some of them arrived, a
// person must look.
func Together(parts ...Status) (Status, error) {
	count := map[Status]int{}
	for _, part := range parts {
		count[part]++
	}
	switch {
	case len(parts) == 0 || count[StatusUnknown] > 0:
		return StatusUnknown, Fail(UnknownResult, "", "the gateway doesn't tell where the money is")
	case count[StatusPending] > 0:
		return StatusPending, nil
	case count[StatusPaid] == len(parts):
		return StatusPaid, nil
	case count[StatusPaid] > 0:
		return StatusUnknown, Fail(UnknownResult, "", "only a part of the money arrived")
	case count[StatusCanceled] == len(parts):
		return StatusCanceled, nil
	}

	return StatusFailed, nil
}
