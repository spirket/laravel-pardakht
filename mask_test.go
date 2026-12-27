package pardakht

import "testing"

func TestWhatTellsWhoPaysIsMasked(t *testing.T) {
	sent := `{"allowedCards":["6037991234561234"],"card_hash":"3BF0","cid":"3BF0","more":[{"key":"nationalId","value":"0012345679"}],"nationalCode":"0012345679"}`
	masked := `{"allowedCards":["603799******1234"],"card_hash":"***","cid":"***","more":[{"key":"nationalId","value":"***"}],"nationalCode":"***"}`
	if got := string(maskJSON([]byte(sent))); got != masked {
		t.Errorf("got %s", got)
	}
}
