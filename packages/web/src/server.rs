//! Phase 0 placeholder for the JSON API. Phase 1 replaces it with the `api`
//! crate copied from sandbox-swift-axum.

use axum::{Json, Router, routing::get};
use serde_json::{Value, json};

pub fn api_router() -> Router {
    Router::new().route("/api/health", get(health))
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}
