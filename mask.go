package pardakht

import (
	"encoding/json"
	"net/url"
	"regexp"
	"strings"
)

// secret has the parts of field names whose values never go to a log.
var secret = regexp.MustCompile(`(?i)token|pass|secret|authorization|(?:^|_)api$|api_?key|(?:merchant|terminal)$|(?:merchant|terminal|acceptor)_?(?:id|code|number|user)|login_?account|^tid$|^pin$|^auth$|^wid$|^account$|^sign$|ticket|address|postal|national|mail|mobile|phone|cell|identity|image|fida|signature|ancestor_?name|company_?(?:id|title)|family_?id|identification|unique_?code|register_?num|fax|(?:^|full_?|payer_?|first_?|last_?|father_?|holder_?)name$|owner$|iban|sheba|birth|street|avenue|parish|house_?no|(?:account|deposit)_?number|pan$|card_?(?:no|num(?:ber)?|hash)?$|^cid$|^value$`)

// digits finds IBANs, and card and mobile numbers, in any text.
var digits = regexp.MustCompile(`\d+`)

// maskText hides the middle of the IBANs, and card and mobile numbers, in text.
func maskText(text string) string {
	return digits.ReplaceAllStringFunc(text, func(run string) string {
		switch n := len(run); {
		case n == 24:
			return run[:2] + "******" + run[20:]
		case n == 16:
			return run[:6] + "******" + run[12:]
		case n == 11 && strings.HasPrefix(run, "09"), n == 12 && strings.HasPrefix(run, "989"):
			return run[:n-7] + "***" + run[n-4:]
		}

		return run
	})
}

func maskField(name, value string) string {
	if masked := maskText(value); masked != value || value == "" {
		return masked
	}
	if secret.MatchString(name) || name == "code" && tenForm.MatchString(value) { // a postal code
		return "***"
	}

	return value
}

func maskValue(name string, value any) any {
	switch value := value.(type) {
	case map[string]any:
		if value["account"] != nil && value["code"] != nil { // the secret of Aqaye Pardakht
			value["code"] = "***"
		}
		for key := range value {
			value[key] = maskValue(key, value[key])
		}
	case []any:
		for i := range value {
			value[i] = maskValue(name, value[i])
		}
	case string:
		return maskField(name, value)
	case json.Number:
		if masked := maskField(name, value.String()); masked != value.String() {
			return masked
		}
	}

	return value
}

// maskJSON hides the secrets of a JSON body, and the numbers of any other.
func maskJSON(data []byte) []byte {
	body := Parse(data)
	if body.value == nil {
		return []byte(maskText(string(data)))
	}
	masked, err := json.Marshal(maskValue("", body.value))
	if err != nil {
		return []byte("***")
	}

	return masked
}

func maskForm(form url.Values) string {
	masked := url.Values{}
	for key, values := range form {
		for _, value := range values {
			masked.Add(key, maskField(key, value))
		}
	}
	text, _ := url.QueryUnescape(masked.Encode())

	return text
}

func maskURL(address string) string {
	base, query, found := strings.Cut(address, "?")
	if !found {
		return maskText(address)
	}
	values, _ := url.ParseQuery(query)

	return maskText(base) + "?" + maskForm(values)
}
