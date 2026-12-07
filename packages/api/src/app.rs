use axum::{
    Json, Router,
    http::{HeaderName, Request, StatusCode},
    response::IntoResponse,
    routing::get,
};
use serde_json::json;
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::{state::AppState, tasks};

const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// Builds the application router. Tests call this directly with `tower::ServiceExt::oneshot`.
///
/// The JSON 404 fallback covers only `/api/*`: the router is merged into the
/// Dioxus server, which renders every other path (sandbox-swift-axum had the
/// fallback on the whole router).
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .nest("/tasks", tasks::routes())
        .fallback(not_found);

    Router::new()
        .nest("/api", api)
        .with_state(state)
        .layer(
            // One INFO line per request (on response) carrying the span fields.
            TraceLayer::new_for_http()
                .on_request(())
                .on_eos(())
                .on_response(DefaultOnResponse::new().level(Level::INFO))
                .make_span_with(|request: &Request<_>| {
                    let request_id = request
                        .headers()
                        .get(&REQUEST_ID)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or_default();
                    // The path is logged without the query string.
                    tracing::info_span!(
                        "request",
                        method = %request.method(),
                        path = request.uri().path(),
                        request_id,
                    )
                }),
        )
        .layer(PropagateRequestIdLayer::new(REQUEST_ID))
        .layer(SetRequestIdLayer::new(REQUEST_ID, MakeRequestUuid))
}

async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok" }))
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, Json(json!({ "error": "Not Found" })))
}
