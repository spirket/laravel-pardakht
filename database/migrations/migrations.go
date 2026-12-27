// Package migrations has the migration that "pardakht:publish migrations" copies
// into an application. Pardakht never runs it by itself.
package migrations

import "go.laravel.com/db"

// All is what an application has in its own list after it published the
// migration. The tests of the package use it.
var All = []db.Migration{
	{Name: "2026_12_26_000000_create_pardakht_tables", Run: createPardakhtTables},
}
