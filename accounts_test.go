package pardakht_test

import (
	"context"
	"errors"
	"net/url"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/config"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/drivers"
	"github.com/spirket/laravel-pardakht/fake"
	"github.com/spirket/laravel-pardakht/jibit"
	"github.com/spirket/laravel-pardakht/zarinpal"
)

var paid = url.Values{"Authority": {"A1"}, "Status": {"OK"}}

func names(infos []pardakht.Info) string {
	var all []string
	for _, info := range infos {
		all = append(all, info.Name)
	}

	return strings.Join(all, " ")
}

func TestAccountsComeFromTheApplicationInEachOperation(t *testing.T) {
	calls := 0
	accounts := []pardakht.GatewayAccount{
		{Name: "zibal-1", Driver: "zibal", Settings: map[string]string{"merchant": "z1"}, Active: true, Priority: 3},
		{Name: "zarinpal-2", Driver: "zarinpal", Settings: map[string]string{"merchant_id": "second"}, Active: true, Priority: 2},
		{Name: "zarinpal-1", Driver: "zarinpal", Settings: map[string]string{"merchant_id": "small"}, Active: true, Priority: 1, Limit: pardakht.Toman(100_000)},
		{Name: "off", Driver: "nextpay", Settings: map[string]string{"api_key": "k"}},
		{Name: "broken", Driver: "jibit", Settings: map[string]string{"api_key": "only this"}, Active: true},
		{Name: "strange", Driver: "nobody", Active: true},
	}
	client := newApp(t, pardakht.New(zarinpal.New()).GatewaysUsing(drivers.All(), func(context.Context) ([]pardakht.GatewayAccount, error) {
		calls++

		return accounts, nil
	}))
	ctx := client.Context()
	bank := httpclienttest.New(client).Respond("*", httpclienttest.JSON(map[string]any{"data": map[string]any{"code": 100, "authority": "A1", "ref_id": 7}, "trackId": 1, "result": 100}))
	sentTo := func(merchant string) {
		t.Helper()
		sent := bank.Sent()
		if got := sent[len(sent)-1].Data()["merchant_id"]; got != merchant {
			t.Errorf("sent to %v, expected %s", got, merchant)
		}
	}

	all := pardakht.Gateways(ctx)
	if names(all) != "zarinpal-1 zarinpal-2 zibal-1" || all[0].Max != pardakht.Toman(100_000) {
		t.Errorf("got %+v", all)
	}
	// One for each gateway: the first that takes the amount.
	for amount, expected := range map[int64]string{250_000: "zarinpal-2 zibal-1", 5_000: "zarinpal-1 zibal-1"} {
		var infos []pardakht.Info
		for _, choice := range pardakht.Available(ctx, pardakht.Toman(amount)) {
			infos = append(infos, choice.Info)
		}
		if names(infos) != expected {
			t.Errorf("%d can go to %s, expected %s", amount, names(infos), expected)
		}
	}

	calls = 0
	o := order("1")
	o.Fallback = []string{"zibal"}
	payment, err := pardakht.Start(ctx, o)
	if err != nil || payment.Gateway != "zarinpal-2" || calls != 1 {
		t.Errorf("got %+v, %v after %d calls", payment, err, calls)
	}
	for name, expected := range map[string]pardakht.Code{
		"zibal": "", "zarinpal-1": pardakht.AmountOutOfRange, "off": pardakht.Unsupported, "nextpay": pardakht.Unsupported,
		"broken": pardakht.Unsupported, "mellat": pardakht.Unsupported,
	} {
		o := order("2")
		o.Gateway = name
		if started, err := pardakht.Start(ctx, o); pardakht.CodeOf(err) != expected || err == nil && started.Gateway != "zibal-1" {
			t.Errorf("%s: got %+v, %v", name, started, err)
		}
	}

	// An admin turns the account off, which works at once and keeps its payments.
	accounts = []pardakht.GatewayAccount{{Name: "zarinpal-2", Driver: "zarinpal", Settings: map[string]string{"merchant_id": "changed"}}}
	if all := pardakht.Gateways(ctx); len(all) > 0 {
		t.Errorf("got %+v", all)
	}
	if _, err := pardakht.Start(ctx, order("3")); pardakht.CodeOf(err) != pardakht.Unsupported {
		t.Errorf("got %v", err)
	}
	if payment, err := pardakht.Verify(ctx, payment, paid); err != nil || !payment.Paid() {
		t.Errorf("got %+v, %v", payment, err)
	}
	sentTo("changed")
	// And a payment from before the accounts still has the gateway of New.
	before := pardakht.Payment{ID: "9", Gateway: "zarinpal", Amount: pardakht.Rial(1000), Token: "A1"}
	if payment, err := pardakht.Verify(ctx, before, paid); err != nil || !payment.Paid() {
		t.Errorf("got %+v, %v", payment, err)
	}
	sentTo("11111111-2222-3333-4444-555555555555")

	accounts = nil
	if all := pardakht.Gateways(ctx); names(all) != "zarinpal" {
		t.Errorf("got %+v", all)
	}
}

func TestAccountsThatCannotBeRead(t *testing.T) {
	client := newApp(t, pardakht.New().GatewaysUsing(drivers.All(), func(context.Context) ([]pardakht.GatewayAccount, error) {
		return nil, errors.New("the database is down")
	}))
	bank := httpclienttest.New(client)
	if payment, err := pardakht.Start(client.Context(), order("1")); pardakht.CodeOf(err) != pardakht.UnknownError || payment.Status != pardakht.StatusFailed {
		t.Errorf("got %+v, %v", payment, err)
	}
	payment := pardakht.Payment{ID: "1", Gateway: "zarinpal", Amount: pardakht.Rial(1000), Token: "A1"}
	if payment, err := pardakht.Verify(client.Context(), payment, paid); err == nil || payment.Status != pardakht.StatusUnknown {
		t.Errorf("got %+v, %v", payment, err)
	}
	if all := pardakht.Gateways(client.Context()); len(all) > 0 {
		t.Errorf("got %+v", all)
	}
	bank.AssertSentCount(0)
}

func TestThePayerThatAGatewayEnforces(t *testing.T) {
	client := newApp(t, pardakht.New(fake.New(), zarinpal.New()))
	ctx := client.Context()
	payer := pardakht.Payer{NationalCode: "0012345679", Cards: []string{"6037-9912-3456-1234", "5022291111115995"}}
	infos := pardakht.Gateways(ctx)
	if got := infos[0].Enforces(payer); !reflect.DeepEqual(got, []pardakht.PayerCheck{pardakht.PayerNationalCode, pardakht.PayerCards}) {
		t.Errorf("fake enforces %v", got)
	}
	if got := infos[1].Enforces(payer); len(got) > 0 {
		t.Errorf("zarinpal enforces %v", got)
	}
	if got := infos[1].Enforces(pardakht.Payer{Cards: payer.Cards[:1]}); !reflect.DeepEqual(got, []pardakht.PayerCheck{pardakht.PayerCard}) {
		t.Errorf("zarinpal enforces %v", got)
	}

	o := order("1")
	o.Payer = payer
	payment, err := pardakht.Start(ctx, o)
	if err != nil {
		t.Fatal(err)
	}
	if payment.Payer.Cards["3BF0EF05D67F6BCDC1E15185E58BD67B0E54FDB7DBEF03062EF0E9FCC01CE91F"] != "603799******1234" {
		t.Errorf("the payment keeps %+v", payment.Payer)
	}
	if payment, err := pardakht.Verify(ctx, payment, nil); err != nil || payment.PayerMatched != pardakht.PayerYes {
		t.Errorf("got %+v, %v", payment, err)
	}
	payment, _ = pardakht.Start(ctx, order("2"))
	if payment, err := pardakht.Verify(ctx, payment, nil); err != nil || payment.PayerMatched != "" {
		t.Errorf("got %+v, %v", payment, err)
	}
}

func TestPayerChecksThatTheGatewayDoesNotHave(t *testing.T) {
	err := jibit.New().Configure(config.NewEnv(map[string]string{"JIBIT_API_KEY": "k", "JIBIT_SECRET_KEY": "s", "JIBIT_PAYER_CHECKS": "national_code,mobile"}))
	if err == nil || !strings.Contains(err.Error(), `JIBIT_PAYER_CHECKS can't have "mobile"`) {
		t.Errorf("got %v", err)
	}
}

func TestTheMigrationIsOnlyPublished(t *testing.T) {
	dir := t.TempDir()
	client := newApp(t, pardakht.New(fake.New()), laraveltest.Env(map[string]string{"PARDAKHT_STORE": "true", "APP_BASE_PATH": dir}))
	client.Command("pardakht:publish migrations").AssertSuccessful()
	path := filepath.Join(dir, "database", "migrations", "2026_12_26_000000_create_pardakht_tables.go")
	published, err := os.ReadFile(path)
	if err != nil || !strings.Contains(string(published), "func createPardakhtTables(") {
		t.Fatalf("published %s, %v", published, err)
	}

	if _, err := os.Stat(filepath.Join(dir, "database", "migrations", "2026_12_27_000000_add_indexes_to_pardakht_tables.go")); err != nil {
		t.Error(err)
	}

	if err := os.WriteFile(path, []byte("mine"), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("pardakht:publish migrations").AssertSuccessful()
	if kept, _ := os.ReadFile(path); string(kept) != "mine" {
		t.Error("the application's file was replaced")
	}
	client.Command("pardakht:publish views").AssertFailed()
}
