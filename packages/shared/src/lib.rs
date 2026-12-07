//! Types shared by the web and iOS clients. No server-only dependencies here:
//! this crate is compiled for wasm32 and iOS too.

use serde::{Deserialize, Serialize};

/// Body of `GET /api/health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub status: String,
}
