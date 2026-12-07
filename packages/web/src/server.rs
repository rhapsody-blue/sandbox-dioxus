//! Server-side setup: the pages (Dioxus server rendering) and the JSON API
//! from the `api` crate in one axum router, with security headers.

use api::{config::Config, db, state::AppState};
use axum::http::{HeaderName, HeaderValue, header};
use tower_http::set_header::SetResponseHeaderLayer;

/// Connects to the database, applies pending migrations, and returns the
/// router `main` serves.
///
/// Logging is left to the Dioxus server, which installs its subscriber before
/// this runs (`api::logging::init` would panic on a second global subscriber).
pub async fn app() -> anyhow::Result<axum::Router> {
    let config = Config::from_env()?;
    let db = db::connect(&config.database_url).await?;
    db::migrate(&db).await?;
    Ok(router(AppState { db }))
}

/// The Dioxus router (pages, assets, dev tooling) merged with the API router
/// (`/api/*`). The API's JSON 404 fallback is scoped to `/api`, so every other
/// path reaches the Dioxus catch-all route.
pub fn router(state: AppState) -> axum::Router {
    let app = dioxus::server::router(crate::App).merge(api::app::router(state));
    SECURITY_HEADERS.iter().fold(app, |app, (name, value)| {
        app.layer(SetResponseHeaderLayer::if_not_present(
            name.clone(),
            HeaderValue::from_static(value),
        ))
    })
}

/// Sent with every response (pages, assets, API). The CSP leaves scripts and
/// styles alone: the Dioxus client needs inline scripts, `eval` (for
/// `document::eval`), and WebAssembly compilation, so a `script-src` would
/// have to allow all of them and would protect little. See AGENTS.md.
const SECURITY_HEADERS: [(HeaderName, &str); 4] = [
    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (header::REFERRER_POLICY, "strict-origin-when-cross-origin"),
    (header::X_FRAME_OPTIONS, "DENY"),
    (
        header::CONTENT_SECURITY_POLICY,
        "base-uri 'self'; form-action 'self'; frame-ancestors 'none'; object-src 'none'",
    ),
];

/// The router as `main` serves it. Run with
/// `docker compose --profile test run --rm test` (the `test` service enables
/// the `server` feature and sets `TEST_DATABASE_URL`).
#[cfg(test)]
mod tests {
    use api::{db, state::AppState};
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode, header},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn app() -> Router {
        let url = std::env::var("TEST_DATABASE_URL").expect(
            "TEST_DATABASE_URL must be set (use `docker compose --profile test run --rm test`)",
        );
        // These tests never query tasks, so the shared test database is enough.
        let db = db::connect(&url)
            .await
            .expect("connect to the test database");
        super::router(AppState { db })
    }

    async fn get(path: &str) -> (StatusCode, Option<String>, String) {
        let response = get_response(path).await;
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            content_type,
            String::from_utf8_lossy(&bytes).into_owned(),
        )
    }

    async fn get_response(path: &str) -> axum::response::Response {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        app().await.oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn every_response_carries_the_security_headers() {
        for path in ["/", "/api/health", "/api/nope", "/no/such/page"] {
            let response = get_response(path).await;
            let headers = response.headers();
            assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff", "{path}");
            assert_eq!(headers[header::X_FRAME_OPTIONS], "DENY", "{path}");
            assert_eq!(
                headers[header::REFERRER_POLICY],
                "strict-origin-when-cross-origin",
                "{path}"
            );
            assert!(
                headers[header::CONTENT_SECURITY_POLICY]
                    .to_str()
                    .unwrap()
                    .contains("frame-ancestors 'none'"),
                "{path}"
            );
        }
    }

    #[tokio::test]
    async fn api_routes_are_served_next_to_the_pages() {
        let (status, content_type, body) = get("/api/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(content_type.as_deref(), Some("application/json"));
        assert_eq!(body, r#"{"status":"ok"}"#);
    }

    #[tokio::test]
    async fn unknown_api_paths_return_json_404() {
        let (status, content_type, body) = get("/api/nope").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(content_type.as_deref(), Some("application/json"));
        assert_eq!(body, r#"{"error":"Not Found"}"#);
    }

    #[tokio::test]
    async fn unknown_pages_render_the_not_found_page() {
        let (status, content_type, body) = get("/no/such/page").await;
        // `ui`'s NotFound page sets the status during server rendering.
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(content_type.is_some_and(|value| value.starts_with("text/html")));
        assert!(body.contains("Page not found"), "body: {body}");
    }

    #[tokio::test]
    async fn the_home_page_is_server_rendered() {
        let (status, _content_type, body) = get("/").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            body.contains("Create and manage your tasks."),
            "body: {body}"
        );
    }
}
