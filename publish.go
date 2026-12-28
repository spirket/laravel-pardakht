package pardakht

import (
	"context"
	"errors"
	"io/fs"
	"os"
	"path/filepath"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"

	"github.com/spirket/laravel-pardakht/database/migrations"
)

const migrationsDir = "database/migrations"

// The names are the ones that earlier versions ran the migrations under, so a
// database that has the tables doesn't make them twice.
var published = []struct{ name, function string }{
	{"2026_12_26_000000_create_pardakht_tables", "createPardakhtTables"},
	{"2026_12_27_000000_add_indexes_to_pardakht_tables", "addIndexesToPardakhtTables"},
}

// publish is the command that copies the package's migrations into the
// application. The package never changes a database by itself.
type publish struct{ config *config.Config }

func (publish) Name() string { return "pardakht:publish" }

func (publish) Description() string { return "Copy Pardakht's migrations into the application" }

func (publish) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "WHAT", Description: "What to copy: migrations", Required: true}}
}

// Run leaves a file that is already there.
func (p publish) Run(_ context.Context, c *console.Console) error {
	if c.Args[0] != "migrations" {
		return console.Usagef("`%s` can't be published; use `migrations`", c.Args[0])
	}

	dir := filepath.Join(p.config.App.BasePath, filepath.FromSlash(migrationsDir))
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return err
	}
	for _, migration := range published {
		name := migrationsDir + "/" + migration.name + ".go"
		source, err := migrations.Sources.ReadFile(migration.name + ".go")
		if err != nil {
			return err
		}
		file, err := os.OpenFile(filepath.Join(dir, migration.name+".go"), os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o644)
		if errors.Is(err, fs.ErrExist) {
			c.Warn("Migration `" + name + "` already exists, so it was left as it is.")
			continue
		}
		if err != nil {
			return err
		}
		_, err = file.Write(source)
		if err := errors.Join(err, file.Close()); err != nil {
			return err
		}
		c.Success("Migration copied to `" + name + "`.")
	}
	c.Line("Add those that `All` in `" + migrationsDir + "/migrations.go` doesn't have, and run `migrate`:")
	for _, migration := range published {
		c.Line(`    {Name: "` + migration.name + `", Run: ` + migration.function + `},`)
	}

	return nil
}
