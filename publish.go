package pardakht

import (
	"context"
	_ "embed"
	"errors"
	"io/fs"
	"os"
	"path/filepath"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
)

const (
	migrationsDir = "database/migrations"
	// The name is the one that earlier versions ran the migration under, so a
	// database that has the tables doesn't make them twice.
	migration = "2026_12_26_000000_create_pardakht_tables"
)

//go:embed database/migrations/2026_12_26_000000_create_pardakht_tables.go
var migrationFile []byte

// publish is the command that copies the package's migration into the
// application. The package never changes a database by itself.
type publish struct{ config *config.Config }

func (publish) Name() string { return "pardakht:publish" }

func (publish) Description() string { return "Copy Pardakht's migration into the application" }

func (publish) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "WHAT", Description: "What to copy: migrations", Required: true}}
}

// Run leaves a file that is already there.
func (p publish) Run(_ context.Context, c *console.Console) error {
	if c.Args[0] != "migrations" {
		return console.Usagef("`%s` can't be published; use `migrations`", c.Args[0])
	}

	name := migrationsDir + "/" + migration + ".go"
	path := filepath.Join(p.config.App.BasePath, filepath.FromSlash(name))
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	file, err := os.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o644)
	if errors.Is(err, fs.ErrExist) {
		c.Warn("Migration `" + name + "` already exists, so it was left as it is.")
		return nil
	}
	if err != nil {
		return err
	}
	_, err = file.Write(migrationFile)
	if err := errors.Join(err, file.Close()); err != nil {
		return err
	}
	c.Success("Migration copied to `" + name + "`.")
	c.Line("Add it to `All` in `" + migrationsDir + "/migrations.go`, and run `migrate`:")
	c.Line(`    {Name: "` + migration + `", Run: createPardakhtTables},`)

	return nil
}
