//! Test helper: serves the `api` router on `127.0.0.1:<random port>` with its
//! own freshly created database, so the `client` and `ui` tests talk to a real
//! HTTP server, as the browser does. Same database setup as `TestApp` in
//! `packages/api/tests/common` (a `test_<uuid>` database on `postgres-test`).

use api::{app, db, state::AppState};

pub struct TestServer {
    /// Origin of the server, e.g. `http://127.0.0.1:41234`.
    pub base_url: String,
    /// Direct database access, e.g. to check what a request stored.
    pub db: toasty::Db,
}

impl TestServer {
    /// Starts the server on the current tokio runtime. It stops with the runtime
    /// (the end of the test).
    pub async fn start() -> Self {
        let db = fresh_database().await;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind a free port");
        let address = listener.local_addr().expect("local address");
        let router = app::router(AppState { db: db.clone() });
        tokio::spawn(async move { axum::serve(listener, router).await });
        Self {
            base_url: format!("http://{address}"),
            db,
        }
    }
}

async fn fresh_database() -> toasty::Db {
    let base_url = std::env::var("TEST_DATABASE_URL").expect(
        "TEST_DATABASE_URL must be set (use `docker compose --profile test run --rm test`)",
    );
    let name = format!("test_{}", uuid::Uuid::new_v4().simple());

    let mut admin = db::connect(&base_url)
        .await
        .expect("connect to the test server");
    toasty::sql::statement(format!("CREATE DATABASE \"{name}\""))
        .exec(&mut admin)
        .await
        .expect("create test database");

    let url = match base_url.rsplit_once('/') {
        Some((server, _)) => format!("{server}/{name}"),
        None => panic!("TEST_DATABASE_URL must end with a database name"),
    };
    let db = db::connect(&url)
        .await
        .expect("connect to the test database");
    db::migrate(&db).await.expect("migrate the test database");
    db
}
