package vandar

import (
	"cmp"
	"context"
	"maps"
	"net/http"
	"net/url"
	"strings"
	"time"

	pardakht "github.com/spirket/laravel-pardakht"
)

// The codes of Vandar's business API: refunds, payouts, and inquiries.
var serviceCodes = map[string]pardakht.Code{
	"business_not_found":                pardakht.InvalidMerchant,
	"business_inactive":                 pardakht.MerchantInactive,
	"permission_denied":                 pardakht.NotAllowed,
	"iban_in_black_list":                pardakht.NotAllowed,
	"reached_iban_daily_limit":          pardakht.NotAllowed,
	"unprocessable_entity":              pardakht.InvalidRequest,
	"refund_validation_failed":          pardakht.InvalidRequest,
	"not_enough_resource":               pardakht.InsufficientBalance,
	"insufficient_fee_wallet_balance":   pardakht.InsufficientBalance,
	"insufficient_wallet_balance":       pardakht.InsufficientBalance,
	"refund_insufficient_balance":       pardakht.InsufficientBalance,
	"refund_amount_below_minimum":       pardakht.AmountOutOfRange,
	"refund_amount_exceeds_transaction": pardakht.RefundExceedsPayment,
	"refund_amount_exceeds_remaining":   pardakht.RefundExceedsPayment,
	"refund_invalid_transaction_status": pardakht.RefundNotAllowed,
	"refund_unsupported_port":           pardakht.RefundNotAllowed,
	"refund_transaction_not_found":      pardakht.PaymentNotFound,
	"refund_fee_calculation_failed":     pardakht.RefundFailed,
	"refund_service_error":              pardakht.GatewayError,
	"iban_inquiry_problem":              pardakht.GatewayError,
	"server_error":                      pardakht.GatewayError,
	"PROVIDER_ERROR":                    pardakht.GatewayError,
}

// Refund gives back all or a part of a payment, from the wallet. Vandar can do
// it only for the payments that went through Saman or Behpardakht.
func (g *Gateway) Refund(ctx context.Context, payment pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	if payment.TrackingCode == "" {
		return refund, pardakht.Fail(pardakht.InvalidState, "", "the payment has no TrackingCode, so it was not verified")
	}
	body := map[string]any{"amount": refund.Amount, "payment_number": pardakht.Number(refund.ID)}
	if refund.Reason != "" {
		body["description"] = refund.Reason
	}
	res, err := g.call(ctx, http.MethodPost, "v3", "transaction/"+url.PathEscape(payment.TrackingCode)+"/refund", body)
	if err != nil {
		return refund, err
	}
	// A big refund goes in several parts.
	var parts []string
	for _, data := range append(res.List("data"), res.At("data")) {
		for _, part := range data.List("results") {
			parts = append(parts, part.Text("gateway_transaction_id"))
		}
	}
	if len(parts) == 0 {
		return refund, pardakht.Fail(pardakht.UnknownResult, "", "the answer has no refund")
	}
	refund.Status, refund.TrackingCode = pardakht.StatusRefundPending, strings.Join(parts, ",")

	return refund, nil
}

// RefundStatus asks where a refund stands. Vandar can't find one by the
// application's ID, so when its answer was lost, a person must look in Vandar's
// panel.
func (g *Gateway) RefundStatus(ctx context.Context, _ pardakht.Payment, refund pardakht.Refund) (pardakht.Refund, error) {
	if refund.TrackingCode == "" {
		return refund, pardakht.Fail(pardakht.UnknownResult, "", "look for the refund in Vandar's panel")
	}
	var parts []pardakht.Status
	for _, id := range strings.Split(refund.TrackingCode, ",") {
		res, err := g.call(ctx, http.MethodGet, "v3", "transaction?channel=refund&id="+url.QueryEscape(id), nil)
		if err != nil {
			return refund, err
		}
		status := pardakht.StatusUnknown
		for _, transaction := range append(res.List("data"), res.At("data")) {
			if transaction.Text("id") != id {
				continue
			}
			switch transaction.Text("status") {
			case "2":
				status = pardakht.StatusPaid
			case "-2", "3":
				status = pardakht.StatusPending
			case "-1", "-3", "-4", "-6":
				status = pardakht.StatusFailed
			}
		}
		parts = append(parts, status)
	}
	status, err := pardakht.Together(parts...)
	switch status {
	case pardakht.StatusPaid:
		refund.Status = pardakht.StatusRefunded
	case pardakht.StatusPending:
		refund.Status = pardakht.StatusRefundPending
	default:
		refund.Status = status
	}

	return refund, err
}

// SendPayout sends money from the wallet, or from what Extra says. Reason is one
// of the central bank's codes, such as GDDS for goods, and is required.
func (g *Gateway) SendPayout(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	switch {
	case payout.Reason == "":
		return payout, pardakht.Fail(pardakht.InvalidRequest, "", "Vandar needs a Reason, such as GDDS")
	case payout.Amount.Rial()%10 != 0:
		return payout, pardakht.Fail(pardakht.AmountOutOfRange, "", "Vandar takes only whole tomans")
	}
	body := map[string]any{"amount": payout.Amount.Rial() / 10, "iban": payout.IBAN, "track_id": payout.ID, "reason_code": payout.Reason}
	if payout.Description != "" {
		body["description"] = payout.Description
	}
	maps.Copy(body, payout.Extra)
	res, err := g.call(ctx, http.MethodPost, "v3", "settlement/store", body)
	if err != nil {
		return payout, err
	}

	return settled(payout, res.List("data", "settlement"))
}

// PayoutStatus asks where a payout stands.
func (g *Gateway) PayoutStatus(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	res, err := g.call(ctx, http.MethodGet, "v4", "settlement/"+url.PathEscape(payout.ID), nil)
	if err != nil {
		return payout, err
	}

	return settled(payout, res.List("data", "settlements"))
}

// CancelPayout takes back a payout of which no part has arrived.
func (g *Gateway) CancelPayout(ctx context.Context, payout pardakht.Payout) (pardakht.Payout, error) {
	res, err := g.call(ctx, http.MethodDelete, "v4", "settlement/"+url.PathEscape(payout.ID), map[string]any{"cancel_mode": "ALL"})
	if err != nil {
		return payout, err
	}

	return settled(payout, res.List("data", "settlements"))
}

func settled(payout pardakht.Payout, settlements []pardakht.Body) (pardakht.Payout, error) {
	var parts []pardakht.Status
	var codes, references []string
	for _, settlement := range settlements {
		status := pardakht.StatusUnknown
		switch settlement.Text("status") {
		case "PENDING", "INIT":
			status = pardakht.StatusPending
		case "DONE":
			status = pardakht.StatusPaid
		case "CANCELED":
			status = pardakht.StatusCanceled
		case "RETURNED", "FAILED":
			status = pardakht.StatusFailed
		}
		parts = append(parts, status)
		codes = append(codes, settlement.Text("transaction_id"))
		if reference := settlement.Text("tracking_code"); reference != "" {
			references = append(references, reference)
		}
	}
	payout.TrackingCode = cmp.Or(strings.Join(codes, ","), payout.TrackingCode)
	payout.Reference = cmp.Or(strings.Join(references, ","), payout.Reference)
	status, err := pardakht.Together(parts...)
	payout.Status = status

	return payout, err
}

// Balance returns what the wallet can pay out.
func (g *Gateway) Balance(ctx context.Context) (pardakht.Money, error) {
	res, err := g.call(ctx, http.MethodGet, "v2", "balance", nil)

	return pardakht.Toman(res.Int("data", "wallet_deductible_amount")), err
}

// AccountOf finds an account. For a card it asks twice, with two fees.
func (g *Gateway) AccountOf(ctx context.Context, cardOrIBAN string) (pardakht.Account, error) {
	account := pardakht.Account{IBAN: cardOrIBAN}
	if !strings.HasPrefix(cardOrIBAN, "IR") {
		res, err := g.inquire(ctx, "card-to-iban", map[string]any{"card_number": cardOrIBAN})
		if err != nil {
			return pardakht.Account{}, err
		}
		account.IBAN = res.Text("iban")
	}
	data, err := g.inquire(ctx, "iban", map[string]any{"iban": account.IBAN})
	if err != nil {
		return account, err
	}
	account.Bank, account.Number = data.Text("bank_name"), data.Text("account_number")
	for _, owner := range data.List("account_owners") {
		account.Owners = append(account.Owners, strings.TrimSpace(owner.Text("firstName")+" "+owner.Text("lastName")))
	}
	if data.Text("account_description") == "حساب فعال است" {
		account.State = pardakht.AccountActive
	}

	return account, nil
}

// Match compares a national code with a mobile number (Shahkar), an IBAN, or a
// name and birth date, and a card with a mobile number.
func (g *Gateway) Match(ctx context.Context, person pardakht.Person) (pardakht.Matching, error) {
	switch person.Given() {
	case "national_code,mobile":
		data, err := g.inquire(ctx, "shahkar", map[string]any{"national_code": person.NationalCode, "mobile": person.Mobile})
		if e, ok := err.(*pardakht.Error); ok && e.BankCode == "UNMATCHED" {
			return pardakht.Matching{}, nil
		}

		return pardakht.Matching{Matched: data.Text("status") == "MATCHED"}, err
	case "national_code,iban":
		data, err := g.inquire(ctx, "match-national-code-iban", map[string]any{"national_code": person.NationalCode, "iban": person.IBAN})

		return pardakht.Matching{Matched: data.Text("result") == "MATCH"}, err
	case "mobile,card":
		data, err := g.inquire(ctx, "match-mobile-card", map[string]any{"mobile": person.Mobile, "card_number": person.Card})

		return pardakht.Matching{Matched: data.Text("result") == "MATCH"}, err
	case "national_code,birth_date,first_name,last_name":
		data, err := g.inquire(ctx, "kyc", map[string]any{
			"national_code": person.NationalCode, "birthday": person.BirthDate, "first_name": person.FirstName, "last_name": person.LastName,
		})
		similarity := int(data.Int("similarity_percentage"))

		return pardakht.Matching{Matched: similarity >= pardakht.SimilarEnough, Similarity: similarity}, err
	}

	return pardakht.Matching{}, pardakht.Fail(pardakht.Unsupported, "", "Vandar can't compare "+person.Given())
}

// IdentityOf finds who has a national code.
func (g *Gateway) IdentityOf(ctx context.Context, nationalCode, birthDate string) (pardakht.Identity, error) {
	data, err := g.inquire(ctx, "nid", map[string]any{"national_code": nationalCode, "birth_date": birthDate, "inquiry_type": "normal"})

	return pardakht.Identity{
		FirstName: data.Text("first_name"), LastName: data.Text("last_name"), FatherName: data.Text("father_name"),
		Gender: data.Text("gender"), Alive: data.Text("aliveness") == "alive",
	}, err
}

// AddressOf finds the address of a postal code.
func (g *Gateway) AddressOf(ctx context.Context, postalCode string) (pardakht.Address, error) {
	data, err := g.inquire(ctx, "postal-code", map[string]any{"postal_code": postalCode})
	var text []string
	for _, field := range []string{"village", "parish", "pre_avenue", "avenue", "house_no", "building_name", "floor_no"} {
		value := strings.TrimSpace(data.Text(field))
		if value == "" {
			continue
		}
		switch field {
		case "house_no":
			value = "پلاک " + strings.TrimSuffix(value, ".0")
		case "floor_no":
			value = "طبقه " + strings.TrimSuffix(value, ".0")
		}
		text = append(text, value)
	}

	return pardakht.Address{
		Province: data.Text("state"), City: cmp.Or(data.Text("location"), data.Text("town_ship")), Text: strings.Join(text, "، "),
	}, err
}

// PhotosOf finds the photos of a person.
func (g *Gateway) PhotosOf(ctx context.Context, nationalCode, birthDate string) (pardakht.Photos, error) {
	data, err := g.inquire(ctx, "nid-image", map[string]any{"national_code": nationalCode, "birth_date": birthDate})
	if err != nil {
		return pardakht.Photos{}, err
	}
	var photos pardakht.Photos
	for _, image := range data.List("images") {
		switch image.Text("type") {
		case "Card":
			photos.Card = image.Text("image")
		case "Cert":
			photos.Certificate = image.Text("image")
		}
	}
	if photos == (pardakht.Photos{}) {
		return photos, pardakht.Fail(pardakht.NotFound, "image_not_found", "")
	}

	return photos, nil
}

// ForeignerOf finds who has a FIDA code.
func (g *Gateway) ForeignerOf(ctx context.Context, fida string) (pardakht.Foreigner, error) {
	data, err := g.inquire(ctx, "fida", map[string]any{"fida_code": fida})

	return pardakht.Foreigner{
		FirstName: data.Text("first_name"), LastName: data.Text("last_name"), FatherName: data.Text("father_name"),
		BirthDate: day(data.Text("birth_date")), Gender: strings.ToLower(data.Text("gender")),
		Nationality: data.Text("nationality_name"), Province: data.Text("province_name"),
	}, err
}

// CompanyOf finds a company.
func (g *Gateway) CompanyOf(ctx context.Context, nationalID string) (pardakht.Company, error) {
	data, err := g.inquire(ctx, "company-information", map[string]any{"company_national_id": nationalID})

	return pardakht.Company{
		NationalID: data.Text("national_id"), Name: data.Text("name"), Type: data.Text("company_type"),
		RegisterNumber: data.Text("register_number"), RegisterDate: data.Text("register_date"),
		PostalCode: data.Text("post_code"), Address: data.Text("address"),
	}, err
}

// SignersOf finds who signs for a company. Vandar doesn't tell their national
// codes.
func (g *Gateway) SignersOf(ctx context.Context, nationalID string) (pardakht.Signers, error) {
	data, err := g.inquire(ctx, "company-signature", map[string]any{"company_national_id": nationalID})
	signers := pardakht.Signers{Rule: data.Text("obligatory_signature_holders")}
	for _, member := range data.List("board_members") {
		signers.Members = append(signers.Members, pardakht.Member{
			Name: member.Text("name"), Position: member.Text("position_name"),
			StartDate: day(member.Text("start_date")), EndDate: day(member.Text("end_date")),
		})
	}

	return signers, err
}

// day returns the date of a time such as 2001-01-06T00:00:00.
func day(at string) string {
	date, _, _ := strings.Cut(at, "T")

	return date
}

// inquire returns the data of an inquiry. Vandar answers 400 when it finds
// nothing.
func (g *Gateway) inquire(ctx context.Context, service string, body map[string]any) (pardakht.Body, error) {
	res, err := g.call(ctx, http.MethodPost, "v3", "customers/inquiry/"+service, body)
	if e, ok := err.(*pardakht.Error); ok && e.Code == pardakht.UnknownError && res.Status == http.StatusBadRequest {
		e.Code = pardakht.NotFound
	}

	return res.At("data"), err
}

func (g *Gateway) call(ctx context.Context, method, version, path string, body map[string]any) (pardakht.Response, error) {
	if g.RefreshToken == "" {
		return pardakht.Response{}, pardakht.Fail(pardakht.Unsupported, "", "this needs Vandar's BUSINESS and REFRESH_TOKEN")
	}
	request := pardakht.Request{Method: method, URL: base + version + "/business/" + url.PathEscape(g.Business) + "/" + path}
	if body != nil {
		request.JSON = body
	}
	res, err := pardakht.Access{Account: []string{base, g.Business, g.RefreshToken}, Fetch: g.login}.Send(ctx, request)
	if err != nil || res.OK() {
		return res, err
	}

	return res, failService(res)
}

const base = "https://api.vandar.io/"

func failService(res pardakht.Response) error {
	code := res.Text("code")
	message := cmp.Or(res.Text("message"), res.Text("error"), res.Text("errors", "error"))
	for _, field := range []string{"track_id", "payment_number"} {
		if len(res.List("errors", field)) > 0 {
			// Both are made here, so the only thing wrong is that Vandar has it.
			return pardakht.Fail(pardakht.DuplicateOrder, code, cmp.Or(res.List("errors", field)[0].Text(), message))
		}
	}
	// Vandar says what it didn't find. Any other page of this status isn't its answer.
	if code == "" && message != "" && res.Status == http.StatusNotFound {
		return pardakht.Fail(pardakht.NotFound, "HTTP 404", message)
	}

	return res.Fail(serviceCodes, code, message)
}

// login gets a new access token. Vandar replaces the refresh token too, and the
// old one ends.
func (g *Gateway) login(ctx context.Context) (string, time.Duration, error) {
	refresh, keep := pardakht.Rotating(ctx, g.RefreshToken, 10*24*time.Hour)
	res, err := pardakht.Send(ctx, pardakht.Request{URL: base + "v3/refreshtoken", JSON: map[string]string{"refreshtoken": refresh}})
	if err != nil {
		return "", 0, err
	}
	token := res.Text("access_token")
	if token == "" {
		return "", 0, failService(res)
	}
	keep(cmp.Or(res.Text("refresh_token"), refresh))

	return token, time.Duration(max(res.Int("expires_in"), 3600)) * time.Second, nil
}
