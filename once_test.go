package pardakht_test

import (
	"net/http"
	"os"
	"strings"
	"sync"
	"sync/atomic"
	"testing"

	"context"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/aqayepardakht"
	"github.com/spirket/laravel-pardakht/database/migrations"
	"github.com/spirket/laravel-pardakht/fake"
	"github.com/spirket/laravel-pardakht/jibit"
)

var (
	settled = pardakht.Payment{ID: "1", Gateway: "jibit", Status: pardakht.StatusPaid, Amount: pardakht.Rial(1_000_000), Token: "3301"}
	half    = pardakht.Refund{ID: "r1", Amount: pardakht.Rial(500_000)}
)

// jibitAt is Jibit whose refunds get these answers, and how many it got.
func jibitAt(client *laraveltest.Client, status string, answers ...httpclienttest.Answer) *atomic.Int32 {
	var sent atomic.Int32
	httpclienttest.New(client).
		Respond("*/tokens", httpclienttest.JSON(map[string]any{"accessToken": "T"})).
		Respond("*/refunds/*", httpclienttest.Text(status)).
		Respond("*/purchases/refund", httpclienttest.AnswerFunc(func(*httpclienttest.Request) httpclienttest.Answer {
			n := int(sent.Add(1))

			return answers[min(n, len(answers))-1]
		}))

	return &sent
}

func jibitAccount() *pardakht.Pardakht {
	return pardakht.New(&jibit.Gateway{APIKey: "k", SecretKey: "s"})
}

var refundTaken = httpclienttest.Text(`{"transferId": "tr-1"}`)

func TestARefundIsSentOnce(t *testing.T) {
	client := newApp(t, jibitAccount())
	sent := jibitAt(client, "{}", refundTaken)
	var wait sync.WaitGroup
	for range 8 {
		wait.Go(func() {
			refund, err := pardakht.RefundPayment(client.Context(), settled, half)
			if err != nil || refund.TrackingCode != "tr-1" || refund.Status != pardakht.StatusRefundPending {
				t.Errorf("got %+v, %v", refund, err)
			}
		})
	}
	wait.Wait()
	if sent.Load() != 1 {
		t.Errorf("sent %d times", sent.Load())
	}

	other := half
	other.Amount = pardakht.Rial(1000)
	if refund, err := pardakht.RefundPayment(client.Context(), settled, other); pardakht.CodeOf(err) != pardakht.DuplicateOrder || refund.Status != pardakht.StatusUnknown {
		t.Errorf("another amount: got %+v, %v", refund, err)
	}
	other.ID = "r2"
	if _, err := pardakht.RefundPayment(client.Context(), settled, other); err != nil || sent.Load() != 2 {
		t.Errorf("another refund: %v, sent %d times", err, sent.Load())
	}
}

func TestALostRefundGoesAgainOnlyWhenItDidNotArrive(t *testing.T) {
	client := newApp(t, jibitAccount())
	sent := jibitAt(client, `{"transfers": []}`, httpclienttest.FailedConnection(), refundTaken)
	for range 2 {
		if refund, err := pardakht.RefundPayment(client.Context(), settled, half); pardakht.CodeOf(err) != pardakht.UnknownResult || refund.Status != pardakht.StatusUnknown {
			t.Errorf("got %+v, %v", refund, err)
		}
	}
	if sent.Load() != 1 {
		t.Errorf("sent %d times", sent.Load())
	}
	if _, err := pardakht.RefundStatus(client.Context(), settled, half); pardakht.CodeOf(err) != pardakht.RefundNotFound {
		t.Fatal(err)
	}
	if _, err := pardakht.RefundPayment(client.Context(), settled, half); err != nil || sent.Load() != 2 {
		t.Errorf("%v, sent %d times", err, sent.Load())
	}
}

func TestARefusedRefundCanGoAgain(t *testing.T) {
	client := newApp(t, jibitAccount())
	sent := jibitAt(client, "{}", httpclienttest.Text(`{"errors": [{"code": "balances.not_enough"}]}`).WithStatus(http.StatusBadRequest), refundTaken)
	if refund, err := pardakht.RefundPayment(client.Context(), settled, half); pardakht.CodeOf(err) != pardakht.RefundFailed || refund.Status != pardakht.StatusFailed {
		t.Errorf("got %+v, %v", refund, err)
	}
	if _, err := pardakht.RefundPayment(client.Context(), settled, half); err != nil || sent.Load() != 2 {
		t.Errorf("%v, sent %d times", err, sent.Load())
	}
}

func TestAPayoutIsSentOnce(t *testing.T) {
	client := newApp(t, pardakht.New(&aqayepardakht.Gateway{Pin: "p", Account: "a", Code: "c"}))
	var sent atomic.Int32
	httpclienttest.New(client).Respond("*", httpclienttest.AnswerFunc(func(*httpclienttest.Request) httpclienttest.Answer {
		sent.Add(1)

		return httpclienttest.FailedConnection()
	}))
	payout := pardakht.Payout{ID: "p1", Gateway: "aqayepardakht", Amount: pardakht.Toman(1000), IBAN: "IR820540102680020817909002"}
	var wait sync.WaitGroup
	for range 4 {
		wait.Go(func() {
			if got, err := pardakht.SendPayout(client.Context(), payout); pardakht.CodeOf(err) != pardakht.UnknownResult || got.Status != pardakht.StatusUnknown {
				t.Errorf("got %+v, %v", got, err)
			}
		})
	}
	wait.Wait()
	if sent.Load() != 1 {
		t.Errorf("sent %d times", sent.Load())
	}
}

// stored runs a test on each database, with the package's tables.
func stored(t *testing.T, p func() *pardakht.Pardakht, test func(t *testing.T, client *laraveltest.Client)) {
	for name, address := range map[string]string{
		"sqlite":   "sqlite://:memory:",
		"postgres": os.Getenv("PARDAKHT_TEST_POSTGRES_URL"),
		"mysql":    os.Getenv("PARDAKHT_TEST_MYSQL_URL"),
	} {
		t.Run(name, func(t *testing.T) {
			if address == "" {
				t.Skip("no database")
			}
			test(t, laraveltest.New(t, laravel.Options{
				Packages:   []laravel.Package{p()},
				Migrations: migrations.All,
				Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
			}, laraveltest.RefreshDatabase, laraveltest.Env(map[string]string{"PARDAKHT_STORE": "true", "DATABASE_URL": address})))
		})
	}
}

func TestTheEventsRememberARefund(t *testing.T) {
	stored(t, jibitAccount, func(t *testing.T, client *laraveltest.Client) {
		ctx := client.Context()
		sent := jibitAt(client, `{"transfers": []}`, httpclienttest.FailedConnection(), refundTaken)
		send := func(code pardakht.Code, times int32) {
			t.Helper()
			if err := cache.Flush(ctx); err != nil {
				t.Fatal(err)
			}
			if _, err := pardakht.RefundPayment(ctx, settled, half); pardakht.CodeOf(err) != code || sent.Load() != times {
				t.Errorf("%v, sent %d times", err, sent.Load())
			}
		}
		send(pardakht.UnknownResult, 1)
		send(pardakht.UnknownResult, 1)
		_, _ = pardakht.RefundStatus(ctx, settled, half)
		send("", 2)
		send("", 2)
	})
}

func TestTheStoredPaymentNeverGoesBack(t *testing.T) {
	stored(t, jibitAccount, func(t *testing.T, client *laraveltest.Client) {
		ctx := client.Context()
		state := "IN_PROGRESS"
		httpclienttest.New(client).
			Respond("*/tokens", httpclienttest.JSON(map[string]any{"accessToken": "T"})).
			Respond("*/purchases?*", httpclienttest.AnswerFunc(func(*httpclienttest.Request) httpclienttest.Answer {
				return httpclienttest.Text(`{"elements": [{"amount": 2500000, "state": "` + state + `"}]}`)
			})).
			Respond("*/purchases", httpclienttest.NewSequence(
				httpclienttest.Text(`{"purchaseId": 3301, "pspSwitchingUrl": "https://bank.test"}`),
				httpclienttest.Text(`{"errors": [{"code": "clientReferenceNumber.duplicated"}]}`).WithStatus(http.StatusBadRequest),
			))
		is := func(status pardakht.Status) {
			t.Helper()
			if found, err := pardakht.Find(ctx, "1"); err != nil || found.Status != status || found.Token != "3301" {
				t.Errorf("found %+v, %v, expected %s", found, err, status)
			}
		}

		payment, err := pardakht.Start(ctx, order("1"))
		if err != nil {
			t.Fatal(err)
		}
		is(pardakht.StatusPending)
		state = "SUCCESS"
		if _, err := pardakht.Verify(ctx, payment, nil); err != nil {
			t.Fatal(err)
		}
		is(pardakht.StatusPaid)
		state = "IN_PROGRESS" // a slow answer from before the verify
		if _, err := pardakht.PaymentStatus(ctx, payment); err != nil {
			t.Fatal(err)
		}
		is(pardakht.StatusPaid)
		if _, err := pardakht.Start(ctx, order("1")); pardakht.CodeOf(err) != pardakht.DuplicateOrder {
			t.Fatal(err)
		}
		is(pardakht.StatusPaid)
		state = "REVERSED"
		if _, err := pardakht.PaymentStatus(ctx, payment); err != nil {
			t.Fatal(err)
		}
		is(pardakht.StatusReversed)
		if history, err := pardakht.History(ctx, "1"); err != nil || len(history) != 5 {
			t.Errorf("history %+v, %v", history, err)
		}
	})
}

func TestTheStoreNeverEndsATransaction(t *testing.T) {
	stored(t, func() *pardakht.Pardakht { return pardakht.New(fake.New()) }, func(t *testing.T, client *laraveltest.Client) {
		if strings.HasSuffix(t.Name(), "mysql") {
			t.Skip("a change of a table ends the test's own transaction there, and a failed query ends none")
		}
		ctx := client.Context()
		payment, err := pardakht.Start(ctx, order("1"))
		if err != nil {
			t.Fatal(err)
		}
		// The table refuses the payment, and its event is still there.
		payment.ID = strings.Repeat("9", 100)
		payment.Gateway = "fake"
		if _, err := db.Exec(ctx, "ALTER TABLE pardakht_payments RENAME TO away"); err != nil {
			t.Fatal(err)
		}
		err = db.Transaction(ctx, func(ctx context.Context) error {
			if _, err := pardakht.Verify(ctx, payment, nil); err != nil {
				return err
			}
			_, err := db.Table("pardakht_events").Where("operation", "=", "start").Update(ctx, db.Values{"bank_code": "kept"})

			return err
		})
		if err != nil {
			t.Fatal(err)
		}
		if history, err := pardakht.History(ctx, payment.ID); err != nil || len(history) != 1 {
			t.Errorf("history %+v, %v", history, err)
		}
		if history, err := pardakht.History(ctx, "1"); err != nil || history[0].BankCode != "kept" {
			t.Errorf("history %+v, %v", history, err)
		}
	})
}

func TestALongTrackingCodeIsStored(t *testing.T) {
	stored(t, jibitAccount, func(t *testing.T, client *laraveltest.Client) {
		jibitAt(client, "{}", httpclienttest.Text(`{"transferId": "`+strings.Repeat("1", 400)+`"}`))
		if _, err := pardakht.RefundPayment(client.Context(), settled, half); err != nil {
			t.Fatal(err)
		}
		if history, err := pardakht.History(client.Context(), "1"); err != nil || len(history) != 1 || len([]rune(history[0].TrackingCode)) != 255 {
			t.Errorf("history %+v, %v", history, err)
		}
	})
}
