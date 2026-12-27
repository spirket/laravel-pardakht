// Package drivers has all gateways of Pardakht by their names, for an application
// that keeps its accounts in a table.
package drivers

import (
	pardakht "github.com/spirket/laravel-pardakht"
	"github.com/spirket/laravel-pardakht/aqayepardakht"
	"github.com/spirket/laravel-pardakht/asanpardakht"
	"github.com/spirket/laravel-pardakht/azki"
	"github.com/spirket/laravel-pardakht/bajet"
	"github.com/spirket/laravel-pardakht/bitpay"
	"github.com/spirket/laravel-pardakht/digipay"
	"github.com/spirket/laravel-pardakht/etebarino"
	"github.com/spirket/laravel-pardakht/fake"
	"github.com/spirket/laravel-pardakht/irandargah"
	"github.com/spirket/laravel-pardakht/irankish"
	"github.com/spirket/laravel-pardakht/jibit"
	"github.com/spirket/laravel-pardakht/mellat"
	"github.com/spirket/laravel-pardakht/nextpay"
	"github.com/spirket/laravel-pardakht/novinopay"
	"github.com/spirket/laravel-pardakht/parsian"
	"github.com/spirket/laravel-pardakht/parspal"
	"github.com/spirket/laravel-pardakht/pasargad"
	"github.com/spirket/laravel-pardakht/payfa"
	"github.com/spirket/laravel-pardakht/payping"
	"github.com/spirket/laravel-pardakht/paystar"
	"github.com/spirket/laravel-pardakht/sadad"
	"github.com/spirket/laravel-pardakht/saman"
	"github.com/spirket/laravel-pardakht/sepal"
	"github.com/spirket/laravel-pardakht/sepehr"
	"github.com/spirket/laravel-pardakht/sepordeh"
	"github.com/spirket/laravel-pardakht/shepa"
	"github.com/spirket/laravel-pardakht/snapppay"
	"github.com/spirket/laravel-pardakht/tara"
	"github.com/spirket/laravel-pardakht/torobpay"
	"github.com/spirket/laravel-pardakht/vandar"
	"github.com/spirket/laravel-pardakht/vibe"
	"github.com/spirket/laravel-pardakht/zarinpal"
	"github.com/spirket/laravel-pardakht/zibal"
)

// All returns the gateways for [pardakht.Pardakht.GatewaysUsing].
func All() pardakht.Drivers {
	return pardakht.Drivers{
		"aqayepardakht": func(name string) pardakht.Gateway { return &aqayepardakht.Gateway{Name: name} },
		"asanpardakht":  func(name string) pardakht.Gateway { return &asanpardakht.Gateway{Name: name} },
		"azki":          func(name string) pardakht.Gateway { return &azki.Gateway{Name: name} },
		"bajet":         func(name string) pardakht.Gateway { return &bajet.Gateway{Name: name} },
		"bitpay":        func(name string) pardakht.Gateway { return &bitpay.Gateway{Name: name} },
		"digipay":       func(name string) pardakht.Gateway { return &digipay.Gateway{Name: name} },
		"etebarino":     func(name string) pardakht.Gateway { return &etebarino.Gateway{Name: name} },
		"fake":          func(name string) pardakht.Gateway { return &fake.Gateway{Name: name} },
		"irandargah":    func(name string) pardakht.Gateway { return &irandargah.Gateway{Name: name} },
		"irankish":      func(name string) pardakht.Gateway { return &irankish.Gateway{Name: name} },
		"jibit":         func(name string) pardakht.Gateway { return &jibit.Gateway{Name: name} },
		"mellat":        func(name string) pardakht.Gateway { return &mellat.Gateway{Name: name} },
		"nextpay":       func(name string) pardakht.Gateway { return &nextpay.Gateway{Name: name} },
		"novinopay":     func(name string) pardakht.Gateway { return &novinopay.Gateway{Name: name} },
		"parsian":       func(name string) pardakht.Gateway { return &parsian.Gateway{Name: name} },
		"parspal":       func(name string) pardakht.Gateway { return &parspal.Gateway{Name: name} },
		"pasargad":      func(name string) pardakht.Gateway { return &pasargad.Gateway{Name: name} },
		"payfa":         func(name string) pardakht.Gateway { return &payfa.Gateway{Name: name} },
		"payping":       func(name string) pardakht.Gateway { return &payping.Gateway{Name: name} },
		"paystar":       func(name string) pardakht.Gateway { return &paystar.Gateway{Name: name} },
		"sadad":         func(name string) pardakht.Gateway { return &sadad.Gateway{Name: name} },
		"saman":         func(name string) pardakht.Gateway { return &saman.Gateway{Name: name} },
		"sepal":         func(name string) pardakht.Gateway { return &sepal.Gateway{Name: name} },
		"sepehr":        func(name string) pardakht.Gateway { return &sepehr.Gateway{Name: name} },
		"sepordeh":      func(name string) pardakht.Gateway { return &sepordeh.Gateway{Name: name} },
		"shepa":         func(name string) pardakht.Gateway { return &shepa.Gateway{Name: name} },
		"snapppay":      func(name string) pardakht.Gateway { return &snapppay.Gateway{Name: name} },
		"tara":          func(name string) pardakht.Gateway { return &tara.Gateway{Name: name} },
		"torobpay":      func(name string) pardakht.Gateway { return &torobpay.Gateway{Name: name} },
		"vandar":        func(name string) pardakht.Gateway { return &vandar.Gateway{Name: name} },
		"vibe":          func(name string) pardakht.Gateway { return &vibe.Gateway{Name: name} },
		"zarinpal":      func(name string) pardakht.Gateway { return &zarinpal.Gateway{Name: name} },
		"zibal":         func(name string) pardakht.Gateway { return &zibal.Gateway{Name: name} },
	}
}
