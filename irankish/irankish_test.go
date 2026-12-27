package irankish

import (
	"crypto/aes"
	"crypto/cipher"
	"crypto/rand"
	"crypto/rsa"
	"crypto/sha256"
	"crypto/x509"
	"encoding/base64"
	"encoding/hex"
	"testing"

	pardakht "github.com/spirket/laravel-pardakht"
)

// The bank opens the envelope with its private key.
func TestEnvelope(t *testing.T) {
	private, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		t.Fatal(err)
	}
	der, _ := x509.MarshalPKIXPublicKey(&private.PublicKey)
	pem := `-----BEGIN PUBLIC KEY-----\n` + base64.StdEncoding.EncodeToString(der) + `\n-----END PUBLIC KEY-----`
	g := &Gateway{TerminalID: "08001234", Password: "0A1B2C3D4E5F6071", PublicKey: pem}

	envelope, err := g.envelope(pardakht.Rial(250_000))
	if err != nil {
		t.Fatal(err)
	}
	data, _ := hex.DecodeString(envelope["data"])
	iv, _ := hex.DecodeString(envelope["iv"])
	proof, err := rsa.DecryptPKCS1v15(nil, private, data) //nolint:staticcheck // see envelope
	if err != nil || len(proof) != 48 {
		t.Fatal(len(proof), err)
	}

	secret, _ := hex.DecodeString("08001234" + "0A1B2C3D4E5F6071" + "000000250000" + "00")
	for range 16 - len(secret)%16 {
		secret = append(secret, byte(16-19%16))
	}
	block, _ := aes.NewCipher(proof[:16])
	cipher.NewCBCEncrypter(block, iv).CryptBlocks(secret, secret)
	if sha256.Sum256(secret) != [32]byte(proof[16:]) {
		t.Fatal("the envelope is of another secret")
	}
}
