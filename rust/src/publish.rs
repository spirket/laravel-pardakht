use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};

use laravel::ErrorContext as _;
use laravel::console::{Console, clap, command};

/// Their names are the ones that earlier versions ran them under, so a database that has the tables
/// doesn't make them twice.
const MIGRATIONS: [(&str, &str); 2] = [
    (
        "2026_12_26_000000_create_pardakht_tables.rs",
        include_str!("../database/migrations/2026_12_26_000000_create_pardakht_tables.rs"),
    ),
    (
        "2026_12_27_000000_add_indexes_to_pardakht_tables.rs",
        include_str!("../database/migrations/2026_12_27_000000_add_indexes_to_pardakht_tables.rs"),
    ),
];

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum What {
    Migrations,
}

/// Copy Pardakht's migrations into the application.
///
/// The package never changes a database by itself. A file that is already there is left as it is.
#[command("pardakht:publish")]
pub async fn publish(
    /// What to copy.
    what: What,
    console: &mut Console,
) -> laravel::Result<()> {
    let What::Migrations = what;
    let directory = laravel::config().app.base_path.join("database/migrations");
    fs::create_dir_all(&directory).context("failed to create `database/migrations`")?;
    for (name, migration) in MIGRATIONS {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(name))
        {
            Ok(mut file) => {
                file.write_all(migration.as_bytes())
                    .with_context(|| format!("failed to write `database/migrations/{name}`"))?;
                console.success(format!(
                    "Migration copied to `database/migrations/{name}`. Build the application, and run `migrate`."
                ));
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                console.info(format!(
                    "Migration `database/migrations/{name}` already exists, so it was left as it is."
                ));
            }
            Err(error) => {
                return Err(error).with_context(|| format!("failed to write `database/migrations/{name}`"));
            }
        }
    }

    Ok(())
}
