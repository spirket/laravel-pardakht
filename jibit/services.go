package jibit

import (
	"cmp"
	"context"
	"crypto/sha256"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"regexp"
	"strings"
	"time"

	pardakht "github.com/spirket/laravel-pardakht"
)

const (
	inquiryBase = "https://napi.jibit.ir/ide/v1/"
	payoutBase  = "https://napi.jibit.ir/cobank/v1/"
)

// The codes of Jibit's inquiries (IDE) that their ends don't tell.
var inquiryCodes = map[string]pardakht.Code{
	"invalid.credentials":       pardakht.InvalidCredentials,
	"invalid.request_body":      pardakht.InvalidRequest,
	"forbidden":                 pardakht.NotAllowed,
	"daily_limit.reached":       pardakht.NotAllowed,
	"handler.too_many_requests": pardakht.TooManyRequests,
	"handler.not_found":         pardakht.Unsupported,
	"handler.not_implemented":   pardakht.Unsupported,
	"parameters.not_acceptable": pardakht.InvalidRequest,
	"card_type.not_supported":   pardakht.Unsupported,
	"providers.not_available":   pardakht.GatewayError,
	"conversion.failed":         pardakht.GatewayError,
	"server.error":              pardakht.GatewayError,
}

// inquiryCode returns the code of an inquiry's error. Jibit has one for each
// field, such as nationalCode.not_valid.
func inquiryCode(bankCode string) (pardakht.Code, bool) {
	if code, known := inquiryCodes[bankCode]; known {
		return code, true
	}
	field, problem, _ := strings.Cut(bankCode, ".")
	switch problem {
	case "not_valid", "is_required", "length_exceeded", "not_provided", "too_many":
		return pardakht.InvalidRequest, true
	case "not_found", "owner_not_found":
		return pardakht.NotFound, true
	case "black_listed":
		return pardakht.NotAllowed, true
	}
	if field == "card" && problem != "" { // it is lost, expired, or stopped
		return pardakht.InvalidState, true
	}

	return "", false
}

var genders = map[string]string{"MALE": "male", "FEMALE": "female"}

// AccountOf finds an account.
func (g *Gateway) AccountOf(ctx context.Context, cardOrIBAN string) (pardakht.Account, error) {
	path := "cards?" + url.Values{"number": {cardOrIBAN}, "iban": {"true"}}.Encode()
	if strings.HasPrefix(cardOrIBAN, "IR") {
		path = "ibans?" + url.Values{"value": {cardOrIBAN}}.Encode()
	}
	res, err := g.inquire(ctx, path)
	info := res.At("ibanInfo")
	account := pardakht.Account{IBAN: info.Text("iban"), Bank: info.Text("bank"), Number: info.Text("depositNumber")}
	for _, owner := range info.List("owners") {
		account.Owners = append(account.Owners, strings.TrimSpace(owner.Text("firstName")+" "+owner.Text("lastName")))
	}
	switch info.Text("status") {
	case "ACTIVE":
		account.State = pardakht.AccountActive
	case "BLOCK_WITH_DEPOSIT", "BLOCK_WITHOUT_DEPOSIT":
		account.State = pardakht.AccountBlocked
	case "IDLE":
		account.State = pardakht.AccountIdle
	}

	return account, err
}

// Match compares a national code with a mobile number (Shahkar), a card, an
// IBAN, or a name and birth date, a card or an IBAN with a name, and a company
// with a mobile number or an IBAN.
func (g *Gateway) Match(ctx context.Context, person pardakht.Person) (pardakht.Matching, error) {
	query := url.Values{}
	for name, value := range map[string]string{
		"nationalCode": person.NationalCode, "mobileNumber": person.Mobile, "cardNumber": person.Card, "iban": person.IBAN, "birthDate": person.BirthDate,
		"legalNationalCode": person.CompanyID,
	} {
		if value != "" {
			query.Set(name, value)
		}
	}
	switch person.Given() {
	case "national_code,birth_date,first_name,last_name":
		query.Set("firstName", person.FirstName)
		query.Set("lastName", person.LastName)
		res, err := g.inquire(ctx, "services/identity/similarity?"+query.Encode())
		similarity := int(min(res.Int("firstNameSimilarityPercentage"), res.Int("lastNameSimilarityPercentage")))

		return pardakht.Matching{Matched: similarity >= pardakht.SimilarEnough, Similarity: similarity}, err
	case "card,first_name,last_name", "iban,first_name,last_name":
		query.Set("name", person.FirstName+" "+person.LastName)
	case "national_code,mobile", "national_code,card", "national_code,iban", "national_code,card,birth_date", "national_code,iban,birth_date",
		"mobile,company_id", "iban,company_id":
	default:
		return pardakht.Matching{}, pardakht.Fail(pardakht.Unsupported, "", "Jibit can't compare "+person.Given())
	}
	res, err := g.inquire(ctx, "services/matching?"+query.Encode())

	return pardakht.Matching{Matched: res.True("matched")}, err
}

// IdentityOf finds who has a national code.
func (g *Gateway) IdentityOf(ctx context.Context, nationalCode, birthDate string) (pardakht.Identity, error) {
	res, err := g.inquire(ctx, "services/identity?"+url.Values{"nationalCode": {nationalCode}, "birthDate": {birthDate}}.Encode())
	info := res.At("identityInfo")

	return pardakht.Identity{
		FirstName: info.Text("firstName"), LastName: info.Text("lastName"), FatherName: info.Text("fatherName"),
		Gender: genders[info.Text("gender")], Alive: info.True("alive"),
	}, err
}

// AddressOf finds the address of a postal code.
func (g *Gateway) AddressOf(ctx context.Context, postalCode string) (pardakht.Address, error) {
	res, err := g.inquire(ctx, "services/postal?code="+url.QueryEscape(postalCode))
	info := res.At("addressInfo")

	return pardakht.Address{Province: info.Text("province"), City: info.Text("city"), Text: info.Text("address")}, err
}

// ForeignerOf finds who has a FIDA code.
func (g *Gateway) ForeignerOf(ctx context.Context, fida string) (pardakht.Foreigner, error) {
	res, err := g.inquire(ctx, "services/foreigners/identity?fida="+fida)
	info := res.At("foreignerIdentityInfo")

	return pardakht.Foreigner{
		FirstName: info.Text("firstName"), LastName: info.Text("lastName"), FatherName: info.Text("fatherName"),
		BirthDate: info.Text("birthDate"), Gender: genders[info.Text("gender")],
		Nationality: info.Text("nationality"), Province: info.Text("provinceName"),
	}, err
}

// CompanyOf finds a company.
func (g *Gateway) CompanyOf(ctx context.Context, nationalID string) (pardakht.Company, error) {
	res, err := g.inquire(ctx, "services/identity/legal?nationalCode="+nationalID)
	info := res.At("legalIdentityInfo")

	return pardakht.Company{
		NationalID: info.Text("nationalCode"), Name: info.Text("name"), Type: info.Text("companyTypeDescription"),
		RegisterNumber: info.Text("registerNumber"), RegisterDate: info.Text("registerDate"),
		PostalCode: info.Text("postalCode"), Address: info.Text("address"),
	}, err
}

// SignersOf finds who signs for a company. Jibit takes a fee for the board and
// one for the signers.
func (g *Gateway) SignersOf(ctx context.Context, nationalID string) (pardakht.Signers, error) {
	res, err := g.inquire(ctx, "services/identity/legal?members=true&nationalCode="+nationalID+"&signHolders=true")
	info := res.At("legalIdentityInfo")
	signers := pardakht.Signers{Rule: info.Text("signatureInfo")}
	for _, member := range info.List("members") {
		signers.Members = append(signers.Members, pardakht.Member{
			Name:         cmp.Or(member.Text("name"), strings.TrimSpace(member.Text("firstName")+" "+member.Text("lastName"))),
			NationalCode: member.Text("nationalCode"), Position: member.Text("position"),
			StartDate: member.Text("startDate"), EndDate: member.Text("endDate"),
		})
	}

	return signers, err
}

func (g *Gateway) inquire(ctx context.Context, path string) (pardakht.Response, error) {
	if g.InquiryAPIKey == "" {
		return pardakht.Response{}, pardakht.Fail(pardakht.Unsupported, "", "this needs Jibit's INQUIRY_API_KEY and INQUIRY_SECRET_KEY")
	}

	return service(ctx, inquiryBase, g.InquiryAPIKey, g.InquirySecretKey, pardakht.Request{Method: http.MethodGet, URL: inquiryBase + path})
}

// SendPayout sends money from Jibit's co-bank account (Cobank). Reason can be
// one of Jibit's names, such as KHARID_KALA.
func (g *Gateway) SendPayout(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	body := map[string]any{"recordTrackId": uuid(payout.ID), "destinationIban": payout.IBAN, "amount": payout.Amount}
	for name, value := range map[string]string{"sourceIban": g.PayoutIBAN, "transferReason": payout.Reason, "requestDescription": payout.Description} {
		if value != "" {
			body[name] = value
		}
	}
	maps.Copy(body, payout.Extra)

	return g.settlement(ctx, payout, pardakht.Request{URL: payoutBase + "orders/settlement", JSON: body})
}

// PayoutStatus asks where a payout stands.
func (g *Gateway) PayoutStatus(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	return g.settlement(ctx, payout, pardakht.Request{Method: http.MethodGet, URL: payoutBase + "orders/settlement/" + uuid(payout.ID)})
}

func (g *Gateway) settlement(ctx context.Context, payout pardakht.Payout, request pardakht.Request) (pardakht.Payout, error) {
	res, err := g.pay(ctx, request)
	if err != nil {
		return payout, err
	}
	var parts []pardakht.Status
	var references []string
	for _, record := range res.List("records") {
		if record.Text("recordType") == "ARCHIVE" { // another record took its place
			continue
		}
		status := pardakht.StatusUnknown
		switch record.Text("state") {
		case "RECEIVED", "WAITING_FOR_FEE", "WAITING_FOR_BALANCE", "SOURCE_PROCESSING", "DESTINATION_PROCESSING", "WAITING_FOR_AUTO_RENEW":
			status = pardakht.StatusPending
		case "TRANSFERRED":
			status = pardakht.StatusPaid
		case "CANCELLED":
			status = pardakht.StatusCanceled
		case "FAILED", "TRANSFERRED_REVERTED":
			status = pardakht.StatusFailed
		}
		parts = append(parts, status)
		if reference := record.Text("bankReferenceNumber"); reference != "" {
			references = append(references, reference)
		}
	}
	payout.TrackingCode = cmp.Or(res.Text("referenceNumber"), payout.TrackingCode)
	payout.Reference = cmp.Or(strings.Join(references, ","), payout.Reference)
	payout.Status, err = pardakht.Together(parts...)

	return payout, err
}

// Balance returns what is left in the account of PayoutIBAN.
func (g *Gateway) Balance(ctx context.Context) (pardakht.Money, error) {
	if g.PayoutAPIKey != "" && g.PayoutIBAN == "" {
		return pardakht.Money{}, pardakht.Fail(pardakht.Unsupported, "", "this needs Jibit's PAYOUT_IBAN")
	}
	res, err := g.pay(ctx, pardakht.Request{Method: http.MethodGet, URL: payoutBase + "orders/balance/" + url.PathEscape(g.PayoutIBAN) + "/aug-balance"})

	return pardakht.Rial(res.Int("realBalance", "remainingBalance")), err
}

func (g *Gateway) pay(ctx context.Context, request pardakht.Request) (pardakht.Response, error) {
	if g.PayoutAPIKey == "" {
		return pardakht.Response{}, pardakht.Fail(pardakht.Unsupported, "", "this needs Jibit's PAYOUT_API_KEY and PAYOUT_SECRET_KEY")
	}

	return service(ctx, payoutBase, g.PayoutAPIKey, g.PayoutSecretKey, request)
}

// service sends a request to one of the products, which have their own keys.
func service(ctx context.Context, base, apiKey, secretKey string, request pardakht.Request) (pardakht.Response, error) {
	access := pardakht.Access{Account: []string{base, apiKey}, Fetch: func(ctx context.Context) (string, time.Duration, error) {
		return login(ctx, base+"tokens/generate", apiKey, secretKey, failService)
	}}
	res, err := access.Send(ctx, request)
	if err == nil && !res.OK() {
		err = failService(res)
	}

	return res, err
}

func failService(res pardakht.Response) error {
	error := res.Body
	if errors := res.List("errors"); len(errors) > 0 {
		error = errors[0]
	}
	bankCode, message := error.Text("code"), error.Text("message")
	if code, known := inquiryCode(bankCode); known {
		return pardakht.Fail(code, bankCode, message)
	}

	return res.Fail(codes, bankCode, message)
}

var uuidForm = regexp.MustCompile(`^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$`)

// uuid returns the ID that Jibit takes: the payout's own when it is a UUID, or
// one that is always the same for it.
func uuid(id string) string {
	if uuidForm.MatchString(id) {
		return id
	}
	hash := sha256.Sum256([]byte(id))
	hash[6], hash[8] = hash[6]&0x0f|0x80, hash[8]&0x3f|0x80

	return fmt.Sprintf("%x-%x-%x-%x-%x", hash[:4], hash[4:6], hash[6:8], hash[8:10], hash[10:16])
}
