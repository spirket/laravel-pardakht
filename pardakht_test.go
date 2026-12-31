package pardakht_test

import (
	"bytes"
	"context"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"strings"
	"sync"
	"sync/atomic"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/eventtest"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/database/migrations"
	"github.com/spirket/laravel-pardakht/digipay"
	"github.com/spirket/laravel-pardakht/fake"
	"github.com/spirket/laravel-pardakht/saman"
	"github.com/spirket/laravel-pardakht/torobpay"
	"github.com/spirket/laravel-pardakht/zarinpal"
)

var env = laraveltest.Env(map[string]string{
	"ZARINPAL_MERCHANT_ID": "11111111-2222-3333-4444-555555555555", "SHOP2_MERCHANT_ID": "22222222-2222-3333-4444-555555555555",
	"DIGIPAY_CLIENT_ID": "c", "DIGIPAY_CLIENT_SECRET": "s3cret", "DIGIPAY_USERNAME": "u", "DIGIPAY_PASSWORD": "pa55word",
	"TOROBPAY_CLIENT_ID": "c", "TOROBPAY_CLIENT_SECRET": "s3cret", "TOROBPAY_USERNAME": "u", "TOROBPAY_PASSWORD": "pa55word",
})

func newApp(t *testing.T, p *pardakht.Pardakht, with ...laraveltest.Option) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{p}}, append([]laraveltest.Option{env}, with...)...)
}

func order(id string) pardakht.Order {
	return pardakht.Order{ID: id, Amount: pardakht.Toman(250_000), CallbackURL: "https://shop.test/callback"}
}

func TestRedirectsOfAGatewayAreNotFollowed(t *testing.T) {
	var followed atomic.Bool
	bank := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/elsewhere" {
			followed.Store(true)
		}
		http.Redirect(w, r, "/elsewhere", http.StatusTemporaryRedirect)
	}))
	defer bank.Close()
	client := newApp(t, pardakht.New(fake.New()))
	res, err := pardakht.Send(client.Context(), pardakht.Request{URL: bank.URL, JSON: map[string]any{"key": "s3cret"}})
	if err != nil || res.Status != http.StatusTemporaryRedirect || followed.Load() {
		t.Errorf("got %d, %v, and followed is %v", res.Status, err, followed.Load())
	}
}

func TestSeveralAccountsOfOneGateway(t *testing.T) {
	client := newApp(t, pardakht.New(zarinpal.New(), &zarinpal.Gateway{Name: "shop2"}))
	bank := httpclienttest.New(client).Respond("*", httpclienttest.JSON(map[string]any{"data": map[string]any{"code": 100, "authority": "A1"}}))

	second := order("1")
	second.Gateway = "shop2"
	payment, err := pardakht.Start(client.Context(), second)
	if err != nil {
		t.Fatal(err)
	}
	if _, err = pardakht.Verify(client.Context(), payment, url.Values{"Authority": {"A1"}, "Status": {"OK"}}); err != nil {
		t.Fatal(err)
	}
	for _, sent := range bank.Sent() {
		if sent.Data()["merchant_id"] != "22222222-2222-3333-4444-555555555555" {
			t.Errorf("%s went to another account", sent.URL)
		}
	}
}

func TestFallbackOnlyWhenThePaymentCannotStart(t *testing.T) {
	client := newApp(t, pardakht.New(zarinpal.New(), fake.New()))
	httpclienttest.New(client).Respond("*", httpclienttest.FailedConnection())

	o := order("1")
	o.Fallback = []string{"fake"}
	payment, err := pardakht.Start(client.Context(), o)
	if err != nil || payment.Gateway != "fake" || payment.Status != pardakht.StatusPending {
		t.Errorf("got %+v, %v", payment, err)
	}
}

// inPlace is a gateway whose payment the application shows in its own page, as
// laravel-card-to-card does.
type inPlace struct{ *fake.Gateway }

func (inPlace) Start(_ context.Context, order pardakht.Order) (pardakht.Payment, error) {
	return pardakht.Payment{Token: "t-" + order.ID}, nil
}

func TestAGatewayWithoutAnAddress(t *testing.T) {
	client := newApp(t, pardakht.New(inPlace{fake.New()}))
	payment, err := pardakht.Start(client.Context(), order("1"))
	if err != nil || payment.Token != "t-1" || payment.RedirectURL != "" {
		t.Errorf("got %+v, %v", payment, err)
	}
}

func TestAvailable(t *testing.T) {
	client := newApp(t, pardakht.New(zarinpal.New(), torobpay.New()))
	httpclienttest.New(client).
		Respond("*/oauth/token", httpclienttest.JSON(map[string]any{"access_token": "T"})).
		Respond("*/eligible*", httpclienttest.JSON(map[string]any{"successful": true, "response": map[string]any{"eligible": true, "title_message": "۴ قسط"}}))

	both := pardakht.Available(client.Context(), pardakht.Toman(250_000))
	if len(both) != 2 || both[1].Note.Title != "۴ قسط" || both[1].Kind != pardakht.PayLater {
		t.Errorf("got %+v", both)
	}
	if small := pardakht.Available(client.Context(), pardakht.Toman(5_000)); len(small) != 1 || small[0].Name != "zarinpal" {
		t.Errorf("got %+v", small)
	}
}

func TestTwoCallbacksAtOnceVerifyOnce(t *testing.T) {
	client := newApp(t, pardakht.New(zarinpal.New()))
	var asked atomic.Int32
	httpclienttest.New(client).Respond("*", httpclienttest.AnswerFunc(func(*httpclienttest.Request) httpclienttest.Answer {
		asked.Add(1)
		return httpclienttest.JSON(map[string]any{"data": map[string]any{"code": 100, "ref_id": 7}})
	}))

	payment := pardakht.Payment{ID: "1", Gateway: "zarinpal", Status: pardakht.StatusPending, Amount: pardakht.Rial(1000), Token: "A1"}
	var first atomic.Int32
	var wait sync.WaitGroup
	for range 5 {
		wait.Go(func() {
			paid, err := pardakht.Verify(client.Context(), payment, url.Values{"Authority": {"A1"}, "Status": {"OK"}})
			if err != nil || paid.TrackingCode != "7" {
				t.Errorf("got %+v, %v", paid, err)
			}
			if !paid.AlreadyVerified {
				first.Add(1)
			}
		})
	}
	wait.Wait()
	if asked.Load() != 1 || first.Load() != 1 {
		t.Errorf("asked %d times, and %d callers were first", asked.Load(), first.Load())
	}
}

func TestVerifyGoesOnWhenTheCustomerCloses(t *testing.T) {
	client := newApp(t, pardakht.New(zarinpal.New()))
	httpclienttest.New(client).Respond("*", httpclienttest.JSON(map[string]any{"data": map[string]any{"code": 100, "ref_id": 7}}))
	ctx, cancel := context.WithCancel(client.Context())
	cancel()

	payment := pardakht.Payment{ID: "1", Gateway: "zarinpal", Amount: pardakht.Rial(1000), Token: "A1"}
	if paid, err := pardakht.Verify(ctx, payment, url.Values{"Authority": {"A1"}, "Status": {"OK"}}); err != nil || !paid.Paid() {
		t.Errorf("got %+v, %v", paid, err)
	}
}

func TestEvents(t *testing.T) {
	client := newApp(t, pardakht.New(fake.New()))
	events := eventtest.New(client)
	payment, _ := pardakht.Start(client.Context(), order("1"))
	_, _ = pardakht.Verify(client.Context(), payment, nil)
	_, _ = pardakht.Reverse(client.Context(), payment)

	events.AssertDispatched(func(e pardakht.Event) bool {
		return e.Operation == pardakht.OpVerify && e.Err == nil && e.Payment.Status == pardakht.StatusPaid
	})
	events.AssertDispatched(func(e pardakht.Event) bool {
		return e.Operation == pardakht.OpReverse && e.Err.Code == pardakht.Unsupported
	})
}

func TestLogsHaveNoSecrets(t *testing.T) {
	var logs bytes.Buffer
	before := slog.Default()
	slog.SetDefault(slog.New(slog.NewTextHandler(&logs, nil)))
	defer slog.SetDefault(before)

	client := newApp(t, pardakht.New(digipay.New()).Configure(func(c *pardakht.Config) { c.LogBodies = true }))
	httpclienttest.New(client).
		Respond("*/oauth/token", httpclienttest.JSON(map[string]any{"access_token": "T0KEN-VALUE", "expires_in": 100})).
		Respond("*", httpclienttest.JSON(map[string]any{"result": map[string]any{"status": 9011, "message": "کارت 6037991234561234 موبایل 09121234567"}}))
	slog.SetDefault(slog.New(slog.NewTextHandler(&logs, nil)))

	o := order("1")
	o.Customer = pardakht.Customer{Mobile: "09121234567"}
	_, _ = pardakht.Start(client.Context(), o)
	payment := pardakht.Payment{ID: "1", Gateway: "digipay", Amount: o.Amount, Token: "t1cket"}
	_, _ = pardakht.Verify(client.Context(), payment, url.Values{"providerId": {"1"}, "amount": {"2500000"}, "trackingCode": {"77"}})

	text := logs.String()
	for _, secret := range []string{"s3cret", "pa55word", "T0KEN-VALUE", "6037991234561234", "09121234567", "t1cket"} {
		if strings.Contains(text, secret) {
			t.Errorf("the log has %s:\n%s", secret, text)
		}
	}
	for _, part := range []string{"603799******1234", "bank_code=9011", "error=unknown_result", "level=ERROR", "http_status=200", "duration_ms=", "pardakht: callback"} {
		if !strings.Contains(text, part) {
			t.Errorf("the log has no %s:\n%s", part, text)
		}
	}
}

func TestStore(t *testing.T) {
	for name, address := range map[string]string{
		"sqlite":   "sqlite://:memory:",
		"postgres": os.Getenv("PARDAKHT_TEST_POSTGRES_URL"),
		"mysql":    os.Getenv("PARDAKHT_TEST_MYSQL_URL"),
	} {
		t.Run(name, func(t *testing.T) {
			if address == "" {
				t.Skip("no database")
			}
			client := laraveltest.New(t, laravel.Options{
				Packages:   []laravel.Package{pardakht.New(fake.New())},
				Migrations: migrations.All, // as an application that published them
				Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
			}, laraveltest.RefreshDatabase, laraveltest.Env(map[string]string{"PARDAKHT_STORE": "true", "DATABASE_URL": address}))
			ctx := client.Context()

			payment, err := pardakht.Start(ctx, order("1"))
			if err != nil {
				t.Fatal(err)
			}
			if _, err := pardakht.Verify(ctx, payment, nil); err != nil {
				t.Fatal(err)
			}
			if _, err := pardakht.RefundPayment(ctx, payment, pardakht.Refund{ID: "r1", Amount: pardakht.Toman(1)}); err != nil {
				t.Fatal(err)
			}
			found, err := pardakht.Find(ctx, "1")
			if err != nil || found.Amount != pardakht.Toman(250_000) || found.Token != "fake-1" || found.Status != pardakht.StatusPaid {
				t.Errorf("found %+v, %v", found, err)
			}
			history, err := pardakht.History(ctx, "1")
			if err != nil || len(history) != 3 || history[2].RefundID != "r1" || history[2].Amount != 10 {
				t.Errorf("history %+v, %v", history, err)
			}
		})
	}
}

func TestCallbackAndRedirect(t *testing.T) {
	var got url.Values
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{pardakht.New(fake.New())},
		Routes: laravel.Routes{Bare: func(route *routing.Router, _ *config.Config) {
			route.Post("/callback", func(r *web.Request) *web.Response {
				got = pardakht.Callback(r)
				return web.Text("ok")
			})
			route.Get("/pay", func(*web.Request) *web.Response {
				return pardakht.Redirect(pardakht.Payment{RedirectURL: "https://bank.test/pay", RedirectFields: map[string]string{"RefId": `"><script>`}})
			})
		}},
	})
	client.Post("/callback?a=1", url.Values{"RefId": {"9"}}).AssertOK()
	if got.Get("a") != "1" || got.Get("RefId") != "9" {
		t.Errorf("got %v", got)
	}
	client.Get("/pay").AssertOK().AssertSee(`action="https://bank.test/pay"`).AssertSee(`&#34;&gt;&lt;script&gt;`)
}

func TestSettingsThatAreMissing(t *testing.T) {
	err := zarinpal.New().Configure(config.NewEnv(nil))
	if err == nil || !strings.Contains(err.Error(), "ZARINPAL_MERCHANT_ID") {
		t.Errorf("got %v", err)
	}
	if err := fake.New().Configure(config.NewEnv(map[string]string{"APP_ENV": "production"})); err == nil {
		t.Error("the fake gateway starts in production")
	}
}

func TestAReceiptPaysForOnePayment(t *testing.T) {
	client := newApp(t, pardakht.New(&saman.Gateway{TerminalID: "2015"}))
	fake := httpclienttest.New(client).Respond("*", httpclienttest.NewSequence(
		httpclienttest.FailedConnection(),
		httpclienttest.Text(`{"ResultCode":0,"TransactionDetail":{"OrginalAmount":1000}}`),
	))
	started := func(id string) (pardakht.Payment, url.Values) {
		return pardakht.Payment{ID: id, Gateway: "saman", Status: pardakht.StatusPending, Amount: pardakht.Rial(1000), Token: "T" + id},
			url.Values{"State": {"OK"}, "Status": {"2"}, "ResNum": {id}, "RefNum": {"receipt"}}
	}

	payment, callback := started("1")
	if _, err := pardakht.Verify(client.Context(), payment, callback); pardakht.CodeOf(err) != pardakht.UnknownResult {
		t.Fatal(err)
	}
	if payment, err := pardakht.Verify(client.Context(), payment, callback); err != nil || !payment.Paid() {
		t.Fatal(payment, err)
	}
	payment, callback = started("2")
	if payment, err := pardakht.Verify(client.Context(), payment, callback); pardakht.CodeOf(err) != pardakht.CallbackMismatch || payment.Paid() {
		t.Fatal(payment, err)
	}
	fake.AssertSentCount(2)
}
