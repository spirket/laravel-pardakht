package azki

import (
	"strings"
	"testing"
	"time"
)

func TestSign(t *testing.T) {
	g := &Gateway{Key: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"}
	signature, err := g.sign("/payment/purchase", time.Unix(1_700_000_000, 0))
	if err != nil || !strings.HasPrefix(signature, "c299081e7624b31e7c4dcb528e4e1881") {
		t.Fatal(signature, err)
	}
}
