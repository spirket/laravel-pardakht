package pardakht

import (
	"encoding/json"
	"encoding/xml"
	"html"
	"regexp"
	"strings"
)

// SOAP is a call to one of the banks' older services. The answer is read like
// JSON: each element that has only text is a field, by its name.
type SOAP struct {
	Namespace string
	Method    string
	// Wrapper is the element around the fields, which the .NET services have.
	Wrapper string
	// Fields are the names and values, in the order of the service's WSDL.
	Fields [][2]string
}

// action is what a .NET service finds the method by. The others want it empty.
func (s SOAP) action() string {
	if s.Wrapper == "" {
		return `""`
	}

	return `"` + s.Namespace + "/" + s.Method + `"`
}

func (s SOAP) xml() string {
	var fields strings.Builder
	for _, field := range s.Fields {
		fields.WriteString("<" + field[0] + ">")
		_ = xml.EscapeText(&fields, []byte(field[1])) // a Builder never fails
		fields.WriteString("</" + field[0] + ">")
	}
	call := `<m:` + s.Method + ` xmlns:m="` + s.Namespace + `">` + fields.String() + `</m:` + s.Method + `>`
	if s.Wrapper != "" {
		call = `<` + s.Method + ` xmlns="` + s.Namespace + `"><` + s.Wrapper + `>` + fields.String() + `</` + s.Wrapper + `></` + s.Method + `>`
	}

	return `<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body>` + call + `</soap:Body></soap:Envelope>`
}

var leaf = regexp.MustCompile(`<(?:[\w.-]+:)?([\w.-]+)(?:\s[^>]*)?>([^<]*)</`)

// leaves returns the elements that have only text, as JSON.
func leaves(data []byte) []byte {
	fields := map[string]string{}
	for _, match := range leaf.FindAllSubmatch(data, -1) {
		fields[string(match[1])] = strings.TrimSpace(html.UnescapeString(string(match[2])))
	}
	if len(fields) == 0 {
		return data
	}
	object, _ := json.Marshal(fields) // text always encodes

	return object
}
