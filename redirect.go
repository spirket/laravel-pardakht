package pardakht

import (
	"bytes"
	"html/template"

	"go.laravel.com/web"
)

// The button is for browsers and policies that don't run the script.
var page = template.Must(template.New("redirect").Parse(`<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>انتقال به درگاه پرداخت</title></head>
<body>
<form method="POST" action="{{.RedirectURL}}">
{{range $name, $value := .RedirectFields}}<input type="hidden" name="{{$name}}" value="{{$value}}">
{{end}}<button>انتقال به درگاه پرداخت</button>
</form>
<script>document.forms[0].submit()</script>
</body>
</html>
`))

func redirectForm(payment Payment) *web.Response {
	var html bytes.Buffer
	if err := page.Execute(&html, payment); err != nil {
		return web.Fail(err)
	}

	return web.HTML(html.String())
}
