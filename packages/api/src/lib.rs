//! Task API (axum + Toasty), copied from sandbox-swift-axum (commit ab192b3).
//!
//! The `web` crate merges [`app::router`] into the Dioxus server; `main.rs`
//! also runs it on its own.

pub mod app;
pub mod config;
pub mod db;
pub mod error;
pub mod json;
pub mod logging;
pub mod state;
pub mod tasks;
