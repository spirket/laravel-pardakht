use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};

use laravel::ErrorContext as _;
use laravel::console::{Console, clap, command};

/// Its name is the one that earlier versions ran it under, so a database that has the tables
/// doesn't make them twice.
const MIGRATION: &str = "database/migrations/2026_12_26_000000_create_pardakht_tables.rs";

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum What {
    Migrations,
}

/// Copy Pardakht's migration into the application.
///
/// The package never changes a database by itself. A file that is already there is left as it is.
#[command("pardakht:publish")]
pub async fn publish(
    /// What to copy.
    what: What,
    console: &mut Console,
) -> laravel::Result<()> {
    let What::Migrations = what;
    let path = laravel::config().app.base_path.join(MIGRATION);
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).context("failed to create `database/migrations`")?;
    }
    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => {
            let migration = include_str!("../database/migrations/2026_12_26_000000_create_pardakht_tables.rs");
            file.write_all(migration.as_bytes())
                .with_context(|| format!("failed to write `{MIGRATION}`"))?;
            console.success(format!(
                "Migration copied to `{MIGRATION}`. Build the application, and run `migrate`."
            ));
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            console.info(format!(
                "Migration `{MIGRATION}` already exists, so it was left as it is."
            ));
        }
        Err(error) => return Err(error).with_context(|| format!("failed to write `{MIGRATION}`")),
    }

    Ok(())
}
