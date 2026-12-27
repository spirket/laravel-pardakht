package pardakht

import (
	"bytes"
	"errors"
	"log/slog"
	"strings"
	"testing"
)

func TestWhatTellsWhoPaysIsMasked(t *testing.T) {
	sent := `{"allowedCards":["6037991234561234"],"card_hash":"3BF0","cid":"3BF0","more":[{"key":"nationalId","value":"0012345679"}],"nationalCode":"0012345679"}`
	masked := `{"allowedCards":["603799******1234"],"card_hash":"***","cid":"***","more":[{"key":"nationalId","value":"***"}],"nationalCode":"***"}`
	if got := string(maskJSON([]byte(sent))); got != masked {
		t.Errorf("got %s", got)
	}
}

func TestTheCauseOfAnErrorIsMasked(t *testing.T) {
	var logs bytes.Buffer
	before := slog.Default()
	slog.SetDefault(slog.New(slog.NewTextHandler(&logs, nil)))
	defer slog.SetDefault(before)

	report(t.Context(), OpStatus, &Error{Code: GatewayUnreachable, Err: errors.New("no answer from /cards/6037991234561234")})
	if text := logs.String(); !strings.Contains(text, "/cards/603799******1234") {
		t.Errorf("got %s", text)
	}
}
