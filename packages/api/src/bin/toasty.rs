//! Toasty's migration CLI for this crate's models.
//!
//! `cargo run -p api --bin toasty -- migration generate --name <name>` (or
//! `make migration NAME=<name>`) writes a new migration to `packages/api/db/`,
//! whatever the working directory. See AGENTS.md ("Migrations").

use toasty_cli::{Config, MigrationConfig, ToastyCli};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url =
        std::env::var("DATABASE_URL").map_err(|_| anyhow::anyhow!("DATABASE_URL must be set"))?;
    let db = api::db::connect(&url).await?;
    let config = Config::new()
        .migration(MigrationConfig::new().path(concat!(env!("CARGO_MANIFEST_DIR"), "/db")));
    ToastyCli::with_config(db, config).parse_and_run().await
}
