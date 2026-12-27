package pardakht_test

import (
	"bytes"
	"log/slog"
	"strings"
	"sync"
	"sync/atomic"
	"testing"

	"go.laravel.com/config"
	"go.laravel.com/eventtest"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/aqayepardakht"
	"github.com/spirket/laravel-pardakht/fake"
	"github.com/spirket/laravel-pardakht/jibit"
	"github.com/spirket/laravel-pardakht/nextpay"
	"github.com/spirket/laravel-pardakht/vandar"
)

var vandarEnv = laraveltest.Env(map[string]string{"APP_ENV": "testing", "VANDAR_BUSINESS": "shop", "VANDAR_REFRESH_TOKEN": "first"})

func TestRefreshTokenOfVandarRotates(t *testing.T) {
	client := newApp(t, pardakht.New(vandar.New()), vandarEnv)
	var logins atomic.Int32
	var valid atomic.Value // the access token that Vandar takes now
	valid.Store("")
	refresh := []string{"first", "second", "third"}
	httpclienttest.New(client).
		Respond("*/refreshtoken", httpclienttest.AnswerFunc(func(r *httpclienttest.Request) httpclienttest.Answer {
			n := logins.Add(1)
			if r.Data()["refreshtoken"] != refresh[n-1] {
				t.Errorf("login %d sent %v", n, r.Data())
			}
			valid.Store("access of " + refresh[n])

			return httpclienttest.JSON(map[string]any{"access_token": "access of " + refresh[n], "refresh_token": refresh[n], "expires_in": 432000})
		})).
		Respond("*/balance", httpclienttest.AnswerFunc(func(r *httpclienttest.Request) httpclienttest.Answer {
			if !r.HasHeader("Authorization", "Bearer "+valid.Load().(string)) {
				return httpclienttest.JSON(map[string]any{}).WithStatus(401)
			}

			return httpclienttest.JSON(map[string]any{"data": map[string]any{"wallet_deductible_amount": 5}})
		}))

	ask := func() {
		var wait sync.WaitGroup
		for range 5 {
			wait.Go(func() {
				if balance, err := pardakht.BalanceOf(client.Context(), "vandar"); err != nil || balance != pardakht.Toman(5) {
					t.Errorf("got %v, %v", balance, err)
				}
			})
		}
		wait.Wait()
	}
	ask()
	valid.Store("another") // the access token ends early
	ask()
	if logins.Load() != 2 {
		t.Errorf("logged in %d times", logins.Load())
	}
}

func TestLogsDoNotTellWhoAPersonIs(t *testing.T) {
	client := newApp(t, pardakht.New(jibit.New(), nextpay.New(), aqayepardakht.New()).Configure(func(c *pardakht.Config) { c.LogBodies = true }),
		laraveltest.Env(map[string]string{"JIBIT_INQUIRY_API_KEY": "k3y", "JIBIT_INQUIRY_SECRET_KEY": "s3cret",
			"NEXTPAY_WID": "w1d", "NEXTPAY_AUTH": "auth-secret", "NEXTPAY_INQUIRY_API": "1nquiry", "AQAYEPARDAKHT_PIN": "shop-pin", "AQAYEPARDAKHT_ACCOUNT": "acc0unt", "AQAYEPARDAKHT_CODE": "c0de"}))
	httpclienttest.New(client).
		Respond("*/tokens/generate", httpclienttest.JSON(map[string]any{"accessToken": "T0KEN-VALUE"})).
		Respond("*/services/postal*", httpclienttest.JSON(map[string]any{"code": "1894156963", "addressInfo": map[string]any{"postalCode": "1894156963", "address": "خیابان زنهاری", "street": "زنهاری"}})).
		Respond("*/services/foreigners/*", httpclienttest.JSON(map[string]any{"fida": "0111111111", "foreignerIdentityInfo": map[string]any{"firstName": "سیدحمزه", "lastName": "وحدت", "ancestorName": "جان علی"}})).
		Respond("*/services/identity/legal*", httpclienttest.JSON(map[string]any{"nationalCode": "10101234567", "legalIdentityInfo": map[string]any{"name": "الکترونیک شمال", "signatureInfo": "دو نفر", "members": []any{map[string]any{"lastName": "میرسپاسی"}}}})).
		Respond("*/services/identity*", httpclienttest.JSON(map[string]any{"nationalCode": "0011111111", "birthDate": "13700131", "identityInfo": map[string]any{"firstName": "الناز", "lastName": "نوروزی", "fatherName": "رضا"}})).
		Respond("*/getmoney", httpclienttest.JSON(map[string]any{"status": "success", "money": 5})).
		Respond("*/get_balance", httpclienttest.JSON(map[string]any{"code": 200, "withdrawableBalanceIRR": 50})).
		Respond("*/sabtahval", httpclienttest.JSON(map[string]any{"code": 200, "data": map[string]any{"match": true, "national_id": "0011111111", "jalali_birth": "13700131", "first_name": "الناز"}})).
		Respond("*", httpclienttest.JSON(map[string]any{"number": "6362141142165890", "ibanInfo": map[string]any{"iban": "IR040620000000203505282003", "depositNumber": "0203505282003", "owners": []any{map[string]any{"firstName": "الناز", "lastName": "نوروزی"}}}}))
	var logs bytes.Buffer
	before := slog.Default()
	slog.SetDefault(slog.New(slog.NewTextHandler(&logs, nil)))
	defer slog.SetDefault(before)

	ctx := client.Context()
	for _, ask := range []func() error{
		func() error { _, err := pardakht.AccountOf(ctx, "jibit", "6362141142165890"); return err },
		func() error { _, err := pardakht.AccountOf(ctx, "jibit", "IR040620000000203505282003"); return err },
		func() error { _, err := pardakht.IdentityOf(ctx, "jibit", "0011111111", "13700131"); return err },
		func() error { _, err := pardakht.AddressOf(ctx, "jibit", "1894156963"); return err },
		func() error { _, err := pardakht.ForeignerOf(ctx, "jibit", "0111111111"); return err },
		func() error { _, err := pardakht.SignersOf(ctx, "jibit", "10101234567"); return err },
		func() error { _, err := pardakht.IdentityOf(ctx, "nextpay", "0011111111", "13700131"); return err },
		func() error { _, err := pardakht.BalanceOf(ctx, "nextpay"); return err },
		func() error { _, err := pardakht.BalanceOf(ctx, "aqayepardakht"); return err },
	} {
		if err := ask(); err != nil {
			t.Fatal(err)
		}
	}
	text := logs.String()
	for _, secret := range []string{"k3y", "s3cret", "w1d", "auth-secret", "1nquiry", "acc0unt", "c0de", "T0KEN-VALUE", "6362141142165890", "0620000000203505282003", "0203505282003", "0011111111", "13700131", "1894156963", "الناز", "نوروزی", "رضا", "زنهاری",
		"سیدحمزه", "وحدت", "جان علی", "0111111111", "10101234567", "میرسپاسی", "الکترونیک", "دو نفر"} {
		if strings.Contains(text, secret) {
			t.Errorf("the log has %s:\n%s", secret, text)
		}
	}
	if !strings.Contains(text, "pardakht: account") || !strings.Contains(text, "636214******5890") {
		t.Errorf("the log misses something:\n%s", text)
	}
}

func TestPayoutsHaveTheirOwnEvent(t *testing.T) {
	client := newApp(t, pardakht.New(vandar.New(), fake.New()), vandarEnv)
	events := eventtest.New(client)
	httpclienttest.New(client).Respond("*", httpclienttest.FailedConnection())

	_, _ = pardakht.SendPayout(client.Context(), pardakht.Payout{ID: "p1", Gateway: "vandar", Amount: pardakht.Toman(5000), IBAN: "IR040620000000203505282003", Reason: "GDDS"})
	_, _ = pardakht.BalanceOf(client.Context(), "vandar")
	events.AssertDispatched(func(e pardakht.PayoutEvent) bool {
		return e.Operation == pardakht.OpPayout && e.Payout.ID == "p1" && e.Payout.Status == pardakht.StatusUnknown && e.Err.Code == pardakht.UnknownResult
	})

	// A company without settings for payments is not on the checkout page, and is
	// not the default.
	if choices := pardakht.Available(client.Context(), pardakht.Toman(5000)); len(choices) != 1 || choices[0].Name != "fake" {
		t.Errorf("got %+v", choices)
	}
	if payment, err := pardakht.Start(client.Context(), order("1")); err != nil || payment.Gateway != "fake" {
		t.Errorf("got %+v, %v", payment, err)
	}
}

func TestSettingsOfSeveralServices(t *testing.T) {
	for want, env := range map[string]map[string]string{
		"JIBIT_API_KEY, JIBIT_SECRET_KEY": {},
		"JIBIT_INQUIRY_SECRET_KEY":        {"JIBIT_INQUIRY_API_KEY": "k"},
		"JIBIT_SECRET_KEY":                {"JIBIT_API_KEY": "k", "JIBIT_INQUIRY_API_KEY": "k", "JIBIT_INQUIRY_SECRET_KEY": "s"},
		"":                                {"JIBIT_PAYOUT_API_KEY": "k", "JIBIT_PAYOUT_SECRET_KEY": "s"},
	} {
		err := jibit.New().Configure(config.NewEnv(env))
		if got := ""; err != nil {
			got = strings.TrimSuffix(strings.TrimPrefix(err.Error(), "pardakht: set "), " in .env")
			if got != want {
				t.Errorf("got %q, expected %q", got, want)
			}
		} else if want != "" {
			t.Errorf("no error, expected %q", want)
		}
	}
}
