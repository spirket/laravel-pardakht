package pardakht_test

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"maps"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/aqayepardakht"
	"github.com/spirket/laravel-pardakht/asanpardakht"
	"github.com/spirket/laravel-pardakht/azki"
	"github.com/spirket/laravel-pardakht/bajet"
	"github.com/spirket/laravel-pardakht/bitpay"
	"github.com/spirket/laravel-pardakht/digipay"
	"github.com/spirket/laravel-pardakht/etebarino"
	"github.com/spirket/laravel-pardakht/irandargah"
	"github.com/spirket/laravel-pardakht/irankish"
	"github.com/spirket/laravel-pardakht/jibit"
	"github.com/spirket/laravel-pardakht/mellat"
	"github.com/spirket/laravel-pardakht/nextpay"
	"github.com/spirket/laravel-pardakht/novinopay"
	"github.com/spirket/laravel-pardakht/parsian"
	"github.com/spirket/laravel-pardakht/parspal"
	"github.com/spirket/laravel-pardakht/pasargad"
	"github.com/spirket/laravel-pardakht/payfa"
	"github.com/spirket/laravel-pardakht/payping"
	"github.com/spirket/laravel-pardakht/paystar"
	"github.com/spirket/laravel-pardakht/sadad"
	"github.com/spirket/laravel-pardakht/saman"
	"github.com/spirket/laravel-pardakht/sepal"
	"github.com/spirket/laravel-pardakht/sepehr"
	"github.com/spirket/laravel-pardakht/sepordeh"
	"github.com/spirket/laravel-pardakht/shepa"
	"github.com/spirket/laravel-pardakht/snapppay"
	"github.com/spirket/laravel-pardakht/tara"
	"github.com/spirket/laravel-pardakht/torobpay"
	"github.com/spirket/laravel-pardakht/vandar"
	"github.com/spirket/laravel-pardakht/vibe"
	"github.com/spirket/laravel-pardakht/zarinpal"
	"github.com/spirket/laravel-pardakht/zibal"
)

var gateways = map[string]func() pardakht.Gateway{
	"zarinpal":      func() pardakht.Gateway { return zarinpal.New() },
	"digipay":       func() pardakht.Gateway { return digipay.New() },
	"torobpay":      func() pardakht.Gateway { return torobpay.New() },
	"zibal":         func() pardakht.Gateway { return zibal.New() },
	"jibit":         func() pardakht.Gateway { return jibit.New() },
	"vandar":        func() pardakht.Gateway { return vandar.New() },
	"payping":       func() pardakht.Gateway { return payping.New() },
	"nextpay":       func() pardakht.Gateway { return nextpay.New() },
	"aqayepardakht": func() pardakht.Gateway { return aqayepardakht.New() },
	"novinopay":     func() pardakht.Gateway { return novinopay.New() },
	"saman":         func() pardakht.Gateway { return saman.New() },
	"sepal":         func() pardakht.Gateway { return sepal.New() },
	"asanpardakht":  func() pardakht.Gateway { return asanpardakht.New() },
	"azki":          func() pardakht.Gateway { return azki.New() },
	"bajet":         func() pardakht.Gateway { return bajet.New() },
	"bitpay":        func() pardakht.Gateway { return bitpay.New() },
	"etebarino":     func() pardakht.Gateway { return etebarino.New() },
	"irandargah":    func() pardakht.Gateway { return irandargah.New() },
	"irankish":      func() pardakht.Gateway { return irankish.New() },
	"mellat":        func() pardakht.Gateway { return mellat.New() },
	"parsian":       func() pardakht.Gateway { return parsian.New() },
	"parspal":       func() pardakht.Gateway { return parspal.New() },
	"pasargad":      func() pardakht.Gateway { return pasargad.New() },
	"payfa":         func() pardakht.Gateway { return payfa.New() },
	"sadad":         func() pardakht.Gateway { return sadad.New() },
	"sepehr":        func() pardakht.Gateway { return sepehr.New() },
	"sepordeh":      func() pardakht.Gateway { return sepordeh.New() },
	"shepa":         func() pardakht.Gateway { return shepa.New() },
	"snapppay":      func() pardakht.Gateway { return snapppay.New() },
	"tara":          func() pardakht.Gateway { return tara.New() },
	"vibe":          func() pardakht.Gateway { return vibe.New() },
	"paystar":       func() pardakht.Gateway { return paystar.New() },
}

type object = map[string]any

// suite is one file of testdata, which Go, Rust, and PHP all pass.
type suite struct {
	Gateway  string
	Env      map[string]string
	Login    *exchange
	Order    json.RawMessage
	Payment  object
	Callback map[string]string
	Cases    []struct {
		Name      string
		Operation string
		Order     json.RawMessage
		Payment   object
		Callback  json.RawMessage
		Refund    pardakht.Refund
		Payout    pardakht.Payout
		Extra     object `json:"payout_extra"`
		Ask       map[string]string
		Delivery  struct {
			Invoice  string
			At       int64
			Products []string
		}
		CachedLogin bool `json:"cached_login"`
		NoLogin     bool `json:"no_login"`
		HTTP        []exchange
		Expect      object
		Error       object
	}
}

type exchange struct {
	Method     string
	URL        string
	Headers    map[string]string
	Sent       object
	SentText   string `json:"sent_text"`
	HTTPStatus int    `json:"http_status"`
	Answer     json.RawMessage
	Answered   map[string]string `json:"answer_headers"`
	Lost       bool
}

func (e exchange) answer() httpclienttest.Answer {
	if e.Lost {
		return httpclienttest.FailedConnection()
	}
	var text string
	response := httpclienttest.Text(string(e.Answer))
	if json.Unmarshal(e.Answer, &text) == nil {
		response = httpclienttest.Text(text)
	}

	for name, value := range e.Answered {
		response = response.WithHeader(name, value)
	}

	return response.WithStatus(max(e.HTTPStatus, 200))
}

func TestGateways(t *testing.T) {
	files, _ := filepath.Glob("testdata/*.json")
	for _, file := range files {
		data, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		var s suite
		if err := json.Unmarshal(data, &s); err != nil {
			t.Fatal(file, err)
		}
		t.Run(strings.TrimSuffix(filepath.Base(file), ".json"), func(t *testing.T) {
			for i := range s.Cases {
				t.Run(s.Cases[i].Name, func(t *testing.T) { s.run(t, i) })
			}
		})
	}
}

func (s suite) run(t *testing.T, i int) {
	c := s.Cases[i]
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{pardakht.New(gateways[s.Gateway]())}}, laraveltest.Env(s.Env))
	ctx := client.Context()

	expected, logins := c.HTTP, 0
	httpclienttest.New(client).Respond("*", httpclienttest.AnswerFunc(func(r *httpclienttest.Request) httpclienttest.Answer {
		if s.Login != nil && !c.NoLogin && r.URL == s.Login.URL {
			logins++
			return s.Login.answer()
		}
		if len(expected) == 0 {
			t.Errorf("sent %s %s, and expected nothing", r.Method, r.URL)
			return httpclienttest.Status(500)
		}
		next := expected[0]
		expected = expected[1:]
		if next.Method == "" {
			next.Method = http.MethodPost
		}
		if r.Method != next.Method || r.URL != next.URL {
			t.Errorf("sent %s %s, expected %s %s", r.Method, r.URL, next.Method, next.URL)
		}
		for name, value := range next.Headers {
			if !r.HasHeader(name, value) {
				t.Errorf("no header %s: %s", name, value)
			}
		}
		contains(t, "sent", next.Sent, body(r))
		if !strings.Contains(string(r.Body), next.SentText) {
			t.Errorf("sent %s, expected %s", r.Body, next.SentText)
		}

		return next.answer()
	}))

	order := c.Order
	if order == nil {
		order = s.Order
	}
	values := maps.Clone(s.Payment)
	maps.Copy(values, c.Payment)
	payment := convert[pardakht.Payment](t, values)
	var callback url.Values
	if fields := s.Callback; string(c.Callback) != "null" {
		if c.Callback != nil {
			fields = nil
			if err := json.Unmarshal(c.Callback, &fields); err != nil {
				t.Fatal(err)
			}
		}
		callback = url.Values{}
		for name, value := range fields {
			callback.Set(name, value)
		}
	}
	if c.CachedLogin {
		// Another request filled the cache with a token that has ended.
		expected = nil
		expected = append(expected, exchange{URL: c.HTTP[0].URL, Answer: []byte(`{"result":{"status":9004}}`)})
		_, _ = pardakht.Verify(ctx, payment, callback)
		expected = c.HTTP
	}

	var result any
	var err error
	switch c.Operation {
	case "start":
		result, err = pardakht.Start(ctx, readOrder(t, order))
	case "verify":
		result, err = pardakht.Verify(ctx, payment, callback)
	case "settle":
		result, err = pardakht.Settle(ctx, payment)
	case "reverse":
		result, err = pardakht.Reverse(ctx, payment)
	case "update":
		result, err = pardakht.Update(ctx, payment, readOrder(t, order))
	case "status":
		result, err = pardakht.PaymentStatus(ctx, payment)
	case "refund":
		result, err = pardakht.RefundPayment(ctx, payment, c.Refund)
	case "refund_status":
		result, err = pardakht.RefundStatus(ctx, payment, c.Refund)
	case "deliver":
		err = pardakht.Deliver(ctx, payment, pardakht.Delivery{Invoice: c.Delivery.Invoice, At: time.Unix(c.Delivery.At, 0), Products: c.Delivery.Products})
		result = payment
	case "payout":
		c.Payout.Extra = c.Extra
		result, err = pardakht.SendPayout(ctx, c.Payout)
	case "payout_status":
		result, err = pardakht.PayoutStatus(ctx, c.Payout)
	case "cancel_payout":
		result, err = pardakht.CancelPayout(ctx, c.Payout)
	case "balance":
		var balance pardakht.Money
		balance, err = pardakht.BalanceOf(ctx, s.Gateway)
		result = object{"balance": balance}
	case "account":
		result, err = pardakht.AccountOf(ctx, s.Gateway, c.Ask["card_or_iban"])
	case "match":
		result, err = pardakht.Match(ctx, s.Gateway, pardakht.Person{
			NationalCode: c.Ask["national_code"], Mobile: c.Ask["mobile"], Card: c.Ask["card"], IBAN: c.Ask["iban"],
			BirthDate: c.Ask["birth_date"], FirstName: c.Ask["first_name"], LastName: c.Ask["last_name"], CompanyID: c.Ask["company_id"],
		})
	case "identity":
		result, err = pardakht.IdentityOf(ctx, s.Gateway, c.Ask["national_code"], c.Ask["birth_date"])
	case "address":
		result, err = pardakht.AddressOf(ctx, s.Gateway, c.Ask["postal_code"])
	case "photos":
		result, err = pardakht.PhotosOf(ctx, s.Gateway, c.Ask["national_code"], c.Ask["birth_date"])
	case "foreigner":
		result, err = pardakht.ForeignerOf(ctx, s.Gateway, c.Ask["fida"])
	case "company":
		result, err = pardakht.CompanyOf(ctx, s.Gateway, c.Ask["national_id"])
	case "signers":
		result, err = pardakht.SignersOf(ctx, s.Gateway, c.Ask["national_id"])
	default:
		t.Fatal("no operation", c.Operation)
	}

	if len(expected) > 0 {
		t.Errorf("did not send %s", expected[0].URL)
	}
	if c.CachedLogin && logins != 2 {
		t.Errorf("logged in %d times, expected 2", logins)
	}
	contains(t, "result", c.Expect, convert[object](t, result))
	if c.Error == nil {
		if err != nil {
			t.Fatal(err)
		}

		return
	}
	e, ok := err.(*pardakht.Error)
	if !ok {
		t.Fatalf("error is %v, expected %v", err, c.Error)
	}
	got := object{"code": string(e.Code), "status": string(e.Status), "bank_code": e.BankCode, "bank_message": e.BankMessage}
	contains(t, "error", c.Error, got)
	if status, has := convert[object](t, result)["status"]; has && status != got["status"] || !has && e.Status != "" {
		t.Errorf("the result has status %v and the error %v", status, got["status"])
	}
	if e.Gateway != s.Gateway || string(e.Operation) != c.Operation {
		t.Errorf("the error is of %s %s", e.Gateway, e.Operation)
	}
}

func body(r *httpclienttest.Request) object {
	var fields object
	if json.NewDecoder(bytes.NewReader(r.Body)).Decode(&fields) == nil {
		return fields
	}
	if form, err := url.ParseQuery(string(r.Body)); err == nil {
		fields = object{}
		for name := range form {
			fields[name] = form.Get(name)
		}
	}

	return fields
}

// readOrder reads an order whose fields are in snake case.
func readOrder(t *testing.T, data json.RawMessage) pardakht.Order {
	t.Helper()
	var order pardakht.Order
	decoder := json.NewDecoder(io.NopCloser(strings.NewReader(strings.NewReplacer(`"callback_url"`, `"CallbackURL"`, `"postal_code"`, `"PostalCode"`).Replace(string(data)))))
	if err := decoder.Decode(&order); err != nil {
		t.Fatal(err)
	}

	return order
}

func convert[T any](t *testing.T, value any) (to T) {
	t.Helper()
	data, err := json.Marshal(value)
	if err == nil {
		err = json.Unmarshal(data, &to)
	}
	if err != nil {
		t.Fatal(err)
	}

	return to
}

// contains checks that got has all of want.
func contains(t *testing.T, path string, want, got any) {
	t.Helper()
	switch want := want.(type) {
	case object:
		fields, _ := got.(object)
		for name, value := range want {
			contains(t, path+"."+name, value, fields[name])
		}
	case []any:
		items, _ := got.([]any)
		if len(items) != len(want) {
			t.Errorf("%s is %v, expected %v", path, got, want)
			return
		}
		for i := range want {
			contains(t, fmt.Sprintf("%s[%d]", path, i), want[i], items[i])
		}
	default:
		if !reflect.DeepEqual(want, got) {
			t.Errorf("%s is %v, expected %v", path, got, want)
		}
	}
}
