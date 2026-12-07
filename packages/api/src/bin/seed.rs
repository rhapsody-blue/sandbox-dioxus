//! Loads the sample tasks shared with the other sandboxes (idempotent: titles
//! that exist are skipped). Adapted from the task part of `bin/users.rs seed`
//! in sandbox-swift-axum (commit 03654e6), without owners.
//!
//! `cargo run -p api --bin seed`

use anyhow::Context;
use api::{
    db,
    tasks::{Task, TaskStatus},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let mut db = db::connect(&url).await?;
    db::migrate(&db).await?;

    let tasks = [
        (
            "Prepare project proposal",
            Some("Outline goals, scope, and timeline."),
            TaskStatus::InProgress,
        ),
        (
            "Review pull requests",
            Some("Check the open PRs before the weekly sync."),
            TaskStatus::Todo,
        ),
        ("Set up CI pipeline", None, TaskStatus::Done),
    ];

    let existing = Task::all().exec(&mut db).await?;
    for (title, description, status) in tasks {
        if existing.iter().any(|task| task.title == title) {
            println!("Skipped task {title:?} (exists)");
            continue;
        }
        toasty::create!(Task {
            title,
            description: description.map(str::to_owned),
            status,
        })
        .exec(&mut db)
        .await?;
        println!("Created task {title:?}");
    }
    Ok(())
}
