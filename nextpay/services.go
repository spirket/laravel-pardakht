package nextpay

import (
	"cmp"
	"context"
	"fmt"
	"regexp"
	"strconv"
	"strings"

	pardakht "github.com/spirket/laravel-pardakht"
)

// The codes of the inquiries. NextPay has no list for its payouts.
var inquiryCodes = map[string]pardakht.Code{
	"400": pardakht.InvalidRequest,
	"402": pardakht.InsufficientBalance,
	"403": pardakht.InvalidCredentials,
	"503": pardakht.GatewayError,
}

var trackerForm = regexp.MustCompile(`^[A-Za-z0-9_-]+$`)

// SendPayout sends money from the balance, which also pays the fee. NextPay
// needs the name of the account's owner in Extra, under "name".
func (g *Gateway) SendPayout(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	name, _ := payout.Extra["name"].(string)
	switch {
	case name == "":
		return payout, pardakht.Fail(pardakht.InvalidRequest, "", "NextPay needs the name of the account's owner in Extra")
	case !trackerForm.MatchString(payout.ID):
		return payout, pardakht.Fail(pardakht.InvalidRequest, "", "NextPay takes only letters, digits, - and _ in the ID")
	}
	form := map[string]string{
		"amount":   strconv.FormatInt(payout.Amount.Rial(), 10),
		"currency": "IRR",
		"sheba":    strings.TrimPrefix(payout.IBAN, "IR"),
		"tracker":  payout.ID,
	}
	for name, value := range payout.Extra {
		form[name] = fmt.Sprint(value)
	}
	res, err := g.pay(ctx, "checkout_withoutfee", form)
	if err != nil {
		return payout, err
	}
	payout.TrackingCode = res.Text("trace")

	return payout, nil
}

// PayoutStatus asks where a payout stands. NextPay explains only the status
// Completed. Any other is [pardakht.UnknownResult] with NextPay's own word, and
// the payout keeps its status.
func (g *Gateway) PayoutStatus(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	res, err := g.pay(ctx, "get_checkout_status_tracker", map[string]string{"tracker": payout.ID})
	if err != nil {
		return payout, err
	}
	payout.TrackingCode = cmp.Or(res.Text("checkoutId"), payout.TrackingCode)
	payout.Reference = cmp.Or(res.Text("trackingNumber"), payout.Reference)
	if status := res.Text("status"); status != "Completed" {
		return payout, pardakht.Fail(pardakht.UnknownResult, status, res.Text("statusDescription"))
	}
	payout.Status = pardakht.StatusPaid

	return payout, nil
}

// Balance returns what can be paid out.
func (g *Gateway) Balance(ctx context.Context) (pardakht.Money, error) {
	res, err := g.pay(ctx, "get_balance", map[string]string{})

	return pardakht.Rial(res.Int("withdrawableBalanceIRR")), err
}

func (g *Gateway) pay(ctx context.Context, method string, form map[string]string) (pardakht.Response, error) {
	if g.WID == "" {
		return pardakht.Response{}, pardakht.Fail(pardakht.Unsupported, "", "this needs NextPay's WID and AUTH")
	}
	form["wid"], form["auth"] = g.WID, g.Auth

	return service(ctx, "gateway/"+method, nil, form)
}

// AccountOf finds the account of a card. NextPay doesn't document what it
// answers for an IBAN.
func (g *Gateway) AccountOf(ctx context.Context, cardOrIBAN string) (pardakht.Account, error) {
	if strings.HasPrefix(cardOrIBAN, "IR") {
		return pardakht.Account{}, pardakht.Fail(pardakht.Unsupported, "", "NextPay finds only the account of a card")
	}
	data, err := g.inquire(ctx, "fullcard", map[string]string{"card": cardOrIBAN})
	if err != nil {
		return pardakht.Account{}, err
	}
	account := pardakht.Account{IBAN: data.Text("iban")}
	if account.IBAN != "" && !strings.HasPrefix(account.IBAN, "IR") {
		account.IBAN = "IR" + account.IBAN
	}
	if name := data.Text("name"); name != "" {
		account.Owners = []string{name}
	}

	return account, nil
}

// Match compares a national code with a mobile number (Shahkar).
func (g *Gateway) Match(ctx context.Context, person pardakht.Person) (pardakht.Matching, error) {
	if given := person.Given(); given != "national_code,mobile" {
		return pardakht.Matching{}, pardakht.Fail(pardakht.Unsupported, "", "NextPay can't compare "+given)
	}
	data, err := g.inquire(ctx, "shahkar", map[string]string{"national_id": person.NationalCode, "mobile": person.Mobile})

	return pardakht.Matching{Matched: data.True("match")}, err
}

// IdentityOf finds who has a national code.
func (g *Gateway) IdentityOf(ctx context.Context, nationalCode, birthDate string) (pardakht.Identity, error) {
	data, err := g.inquire(ctx, "sabtahval", map[string]string{
		"national_id": nationalCode, "birth_year": birthDate[:4], "birth_month": birthDate[4:6], "birth_day": birthDate[6:],
	})
	if err != nil {
		return pardakht.Identity{}, err
	}
	if !data.True("match") {
		return pardakht.Identity{}, pardakht.Fail(pardakht.NotFound, "", "the national code and the birth date don't belong together")
	}

	return pardakht.Identity{
		FirstName: data.Text("first_name"), LastName: data.Text("last_name"), FatherName: data.Text("father_name"), Alive: data.Text("is_alive") == "1",
	}, nil
}

// AddressOf is not at NextPay.
func (g *Gateway) AddressOf(context.Context, string) (pardakht.Address, error) {
	return pardakht.Address{}, pardakht.Fail(pardakht.Unsupported, "", "NextPay has no addresses")
}

func (g *Gateway) inquire(ctx context.Context, method string, form map[string]string) (pardakht.Body, error) {
	if g.InquiryAPI == "" {
		return pardakht.Body{}, pardakht.Fail(pardakht.Unsupported, "", "this needs NextPay's INQUIRY_API")
	}
	form["inquiry_api"] = g.InquiryAPI
	res, err := service(ctx, "inquiry/"+method, inquiryCodes, form)

	return res.At("data"), err
}

func service(ctx context.Context, path string, codes map[string]pardakht.Code, form map[string]string) (pardakht.Response, error) {
	res, err := pardakht.Send(ctx, pardakht.Request{URL: "https://nextpay.org/nx/" + path, Form: pardakht.Form(form)})
	if err != nil {
		return res, err
	}
	if code := res.Text("code"); code != "200" {
		return res, res.Fail(codes, code, cmp.Or(res.Text("message"), res.Text("error")))
	}

	return res, nil
}
