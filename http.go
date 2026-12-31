package pardakht

import (
	"bytes"
	"cmp"
	"context"
	"crypto/sha256"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"log/slog"
	"math"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/httpclient"
)

// Request is what a [Gateway] sends.
type Request struct {
	Method string // POST when it is empty
	URL    string
	Client *httpclient.Client // with the headers; may be nil
	JSON   any                // the body, or
	Form   url.Values         // a form, or
	SOAP   *SOAP              // a call to an older service
}

// Send sends a gateway's request once, and logs it. No answer is
// [GatewayUnreachable]; any answer, whatever its status is, is a [Response].
func Send(ctx context.Context, request Request) (Response, error) {
	p, started := from(ctx), time.Now()
	client := request.Client
	if client == nil {
		client = httpclient.AcceptJSON()
	}
	// A redirect would take the request, with its keys, to another address.
	client = client.Timeout(p.config.Timeout).CheckRedirect(func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse })
	sent := func() string { return "" } // only for the log
	switch {
	case request.JSON != nil:
		data, err := json.Marshal(request.JSON)
		if err != nil {
			return Response{}, err
		}
		client = client.Body(data, "application/json; charset=UTF-8")
		sent = func() string { return string(maskJSON(data)) }
	case request.Form != nil:
		client = client.Form(request.Form)
		sent = func() string { return maskForm(request.Form) }
	case request.SOAP != nil:
		client = client.Header("SOAPAction", request.SOAP.action()).Body([]byte(request.SOAP.xml()), "text/xml; charset=UTF-8")
		sent = func() string {
			fields := url.Values{}
			for _, field := range request.SOAP.Fields {
				fields.Set(field[0], field[1])
			}

			return maskForm(fields)
		}
	}

	method := cmp.Or(request.Method, http.MethodPost)
	res, err := client.Send(ctx, method, request.URL)
	attrs := []any{"method", method, "url", maskURL(request.URL), "duration_ms", time.Since(started).Milliseconds()}
	if p.config.LogBodies {
		attrs = append(attrs, "sent", sent())
	}
	if err != nil {
		if _, lost := errors.AsType[*httpclient.ConnectionError](err); !lost {
			return Response{}, err
		}
		slog.WarnContext(ctx, "pardakht: no answer", append(attrs, "error", maskText(err.Error()))...)

		return Response{}, &Error{Code: GatewayUnreachable, Err: err}
	}
	data := res.Body
	if request.SOAP != nil {
		data = leaves(data)
	}
	if p.config.LogBodies {
		attrs = append(attrs, "received", string(maskJSON(data)))
	}
	slog.InfoContext(ctx, "pardakht: request", append(attrs, "http_status", res.Status)...)

	return Response{Status: res.Status, Header: res.Header, Raw: string(res.Body), Body: Parse(data)}, nil
}

// Response is a gateway's answer.
type Response struct {
	Status int
	Header http.Header
	Raw    string // for the gateways that answer with something other than JSON
	Body
}

// OK reports whether the HTTP status is a 2xx, and the answer is not a web page:
// a gateway that is closed for repairs can send one with the status 200.
func (r Response) OK() bool {
	start := strings.ToLower(strings.TrimSpace(r.Raw[:min(len(r.Raw), 200)]))

	return r.Status >= 200 && r.Status < 300 && !strings.HasPrefix(start, "<!doctype html") && !strings.HasPrefix(start, "<html")
}

// Fail returns the error for an answer that has a code of the gateway, or none
// that the gateway's codes have.
func (r Response) Fail(codes map[string]Code, bankCode, bankMessage string) *Error {
	if code, known := codes[bankCode]; known {
		return Fail(code, bankCode, bankMessage)
	}
	if bankCode == "" {
		bankCode = "HTTP " + strconv.Itoa(r.Status)
	}
	switch {
	case r.Status == http.StatusUnauthorized:
		return Fail(InvalidCredentials, bankCode, bankMessage)
	case r.Status == http.StatusTooManyRequests:
		return Fail(TooManyRequests, bankCode, bankMessage)
	case r.Status >= 500:
		return Fail(GatewayError, bankCode, bankMessage)
	}

	return Fail(UnknownError, bankCode, bankMessage)
}

// Claim keeps the receipt that the callback brought for this payment only. It is
// for a [Gateway] whose bank knows a payment by its receipt and not by its
// token: without it, a customer could bring the receipt of one order to another
// order of the same amount. Such banks take a new receipt back within the hour.
func Claim(ctx context.Context, payment Payment, receipt string) error {
	key := cacheKey("receipt", payment.Gateway, receipt)
	added, err := cache.Add(ctx, key, payment.Token, 24*time.Hour)
	if err == nil && !added {
		var owner string
		if owner, _, err = cache.Get[string](ctx, key); err == nil && owner != payment.Token {
			return Fail(CallbackMismatch, "", "the receipt is of another payment")
		}
	}
	if err != nil {
		slog.ErrorContext(ctx, "pardakht: receipt not kept", "error", err)
	}

	return nil
}

// Body is JSON whose types can't be trusted: gateways write the same number
// with and without quotes, and an empty object as a list. What is missing
// reads as empty.
type Body struct{ value any }

// Parse reads JSON, for the gateways that put it in a field of the callback.
func Parse(data []byte) Body {
	decoder := json.NewDecoder(bytes.NewReader(data))
	decoder.UseNumber() // a tracking code can be too long for a float
	var body Body
	if decoder.Decode(&body.value) != nil {
		body.value = nil
	}

	return body
}

// At returns the value under these keys.
func (b Body) At(keys ...string) Body {
	for _, key := range keys {
		object, _ := b.value.(map[string]any)
		b.value = object[key]
	}

	return b
}

// Text returns the text or number under these keys.
func (b Body) Text(keys ...string) string {
	switch value := b.At(keys...).value.(type) {
	case string:
		return value
	case json.Number:
		return whole(value.String())
	}

	return ""
}

// whole writes a number such as 100.0 or 2.5E7, as some services do, without its
// decimals and exponent when it has none left. Any other number stays as it is.
func whole(number string) string {
	if !strings.ContainsAny(number, ".eE") {
		return number
	}
	n, err := strconv.ParseFloat(number, 64)
	if err != nil || n != math.Trunc(n) || math.Abs(n) >= 1e15 {
		return number
	}

	return strconv.FormatInt(int64(n), 10)
}

// Int returns the number under these keys, without its decimals.
func (b Body) Int(keys ...string) int64 {
	whole, _, _ := strings.Cut(b.Text(keys...), ".")
	n, _ := strconv.ParseInt(whole, 10, 64)

	return n
}

// True reports whether the value under these keys is true.
func (b Body) True(keys ...string) bool {
	yes, _ := b.At(keys...).value.(bool)

	return yes
}

// Has reports whether there is a value under these keys, also an empty list.
func (b Body) Has(keys ...string) bool { return b.At(keys...).value != nil }

// List returns the values of the list under these keys. It is nil when there is
// no list, and empty for an empty one.
func (b Body) List(keys ...string) []Body {
	values, ok := b.At(keys...).value.([]any)
	if !ok {
		return nil
	}
	list := make([]Body, len(values))
	for i, value := range values {
		list[i].value = value
	}

	return list
}

// Access keeps a gateway's access token in the cache, for the gateways that
// give one for some time.
type Access struct {
	// Account tells the tokens of two accounts apart.
	Account []string
	// Fetch gets a new token and how long it lives.
	Fetch func(ctx context.Context) (token string, life time.Duration, err error)
}

// Send adds the access token to a request. A gateway that answers 401 did
// nothing, so the request goes once more with a new token.
func (a Access) Send(ctx context.Context, request Request) (Response, error) {
	key := cacheKey(append([]string{"token"}, a.Account...)...)
	token, cached, err := cache.Get[string](ctx, key)
	if err != nil {
		slog.ErrorContext(ctx, "pardakht: no cache", "error", err)
	}
	for {
		if !cached {
			if token, err = a.login(ctx, key, token); err != nil {
				return Response{}, err
			}
		}
		again := request
		if again.Client == nil {
			again.Client = httpclient.AcceptJSON()
		}
		again.Client = again.Client.Token(token)
		response, err := Send(ctx, again)
		if err != nil || response.Status != http.StatusUnauthorized || !cached {
			return response, err
		}
		cached = false
	}
}

// login gets a new token, and one is enough for all requests that need it at the
// same time. ended is the token that doesn't work any more.
func (a Access) login(ctx context.Context, key, ended string) (string, error) {
	timeout := from(ctx).config.Timeout
	lock := cache.Lock(key+":login", 2*timeout)
	if err := lock.Block(ctx, timeout); err != nil {
		slog.ErrorContext(ctx, "pardakht: no lock", "error", err)
	} else {
		defer lock.Release(ctx)
		if token, ok, _ := cache.Get[string](ctx, key); ok && token != ended {
			return token, nil
		}
	}
	token, life, err := a.Fetch(ctx)
	if err != nil {
		return "", err
	}
	if err := cache.Put(ctx, key, token, max(life-time.Minute, time.Second)); err != nil {
		slog.ErrorContext(ctx, "pardakht: not cached", "error", err)
	}

	return token, nil
}

// Rotating returns the newest value of a secret that its service replaces at
// each use, such as a refresh token, and a function that keeps the next one. The
// first is the application's setting, and a new setting starts over.
func Rotating(ctx context.Context, first string, life time.Duration) (newest string, keep func(next string)) {
	key := cacheKey("rotating", first)
	newest, ok, err := cache.Get[string](ctx, key)
	if err != nil {
		slog.ErrorContext(ctx, "pardakht: no cache", "error", err)
	}
	if !ok {
		newest = first
	}

	return newest, func(next string) {
		if err := cache.Put(ctx, key, next, life); err != nil {
			slog.ErrorContext(ctx, "pardakht: a new refresh token is lost, and the application needs one from the gateway's panel", "error", err)
		}
	}
}

// Number returns an order's ID for a bank that takes only numbers: the ID itself
// when it is a number of up to 15 digits, or 15 digits made from it.
func Number(id string) string {
	if n, err := strconv.ParseUint(id, 10, 64); err == nil && len(id) <= 15 && strconv.FormatUint(n, 10) == id {
		return id
	}
	hash := sha256.Sum256([]byte(id))

	return strconv.FormatUint(100_000_000_000_000+binary.BigEndian.Uint64(hash[:])>>4%900_000_000_000_000, 10)
}

// Tehran is the time that the banks write without a zone. Iran has no summer time.
var Tehran = time.FixedZone("Asia/Tehran", 12_600)

// Form returns the values that are not empty as a form, and then the order's
// Extra.
func Form(values map[string]string, extra ...map[string]any) url.Values {
	form := url.Values{}
	for key, value := range values {
		if value != "" {
			form.Set(key, value)
		}
	}
	for _, fields := range extra {
		for key, value := range fields {
			form.Set(key, fmt.Sprint(value))
		}
	}

	return form
}
