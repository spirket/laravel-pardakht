// Package migrations has the migrations that "pardakht:publish migrations" copies
// into an application. Pardakht never runs them by itself.
package migrations

import (
	"embed"

	"go.laravel.com/db"
)

// Sources has the files of the migrations.
//
//go:embed 2*.go
var Sources embed.FS

// All is what an application has in its own list after it published the
// migrations. The tests of the package use it.
var All = []db.Migration{
	{Name: "2026_12_26_000000_create_pardakht_tables", Run: createPardakhtTables},
	{Name: "2026_12_27_000000_add_indexes_to_pardakht_tables", Run: addIndexesToPardakhtTables},
}
