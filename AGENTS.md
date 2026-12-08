# Agent guidance

## Documentation maintenance

- Keep `README.md` (how to run things) and this file (how the code is organized and why) in sync with the code. Update them in the same change that makes them stale.
- All comments and strings in source code are in English.

## Project overview

A task management demo with the same CRUD features and a similar (simple) UI as the other sandboxes (`sandbox-go-nuxtjs`, `sandbox-swift-axum`, `sandbox-topcoat`, `sandbox-cakephp`, `sandbox-rails-hotwire`, `sandbox-rails-vuejs-inertia`, `sandbox-bun-hono-react-router`, `sandbox-nextjs`), built with Dioxus 0.7 fullstack as a web app.

Where things come from:

- JSON API (axum + Toasty, validation, errors, migrations, tests): copied wholesale from `sandbox-swift-axum`'s `api/` at commit `ab192b3` (task CRUD, before authentication), with only the changes needed to live in this workspace and inside the Dioxus server. Authentication comes later from commit `03654e6`.
- API contract: `openapi/openapi.yaml`, copied from `sandbox-swift-axum` at `ab192b3`.
- Screens, components, Tailwind theme, and class sets: `sandbox-go-nuxtjs` (`web/app/`), rewritten from Vue to RSX.
- Visible texts follow `sandbox-rails-hotwire` ("Create and manage your tasks.", "No tasks yet", "Task not found.", ...).

### Roadmap

| Phase | Scope | Status |
| --- | --- | --- |
| 0 | Workspace scaffold, Docker dev environment, layout shell, placeholder `/api/health`, capability checks | Done |
| 1 | Why the iOS app was set aside with the current versions (now `packages/mobile/AGENTS.md`) | Done |
| 2 | Copy the `api` crate from `sandbox-swift-axum` and serve it from the Dioxus server | Done |
| 3 | CRUD screens (`shared`, `client`, `ui`) and tests | Done |
| 4 | Quality checks (fmt, clippy for native and wasm, dependency audit), release build, docs | Done |
| 5 (later) | Authentication (from `sandbox-swift-axum` commit `03654e6`) | |

Out of scope: the iOS app (see [packages/mobile/AGENTS.md](packages/mobile/AGENTS.md): Dioxus 0.7 mobile crashes at launch with the iOS 27 SDK; the directory holds only those notes, no crate) and other mobile or desktop builds, Dioxus server functions, E2E tests, Git hooks, Dev Container, production Dockerfile and deployment, CI, `priority` / `dueDate` UI, paging and search.

## Runtime and dependencies

- Everything runs in Docker Compose; the host needs only Docker.
- `Dockerfile.dev` (image `sandbox-dioxus-dev`, shared by the Compose services that build Rust): `rust:1.100.1-trixie` plus `rustfmt`, `clippy`, the `wasm32-unknown-unknown` target, and `dioxus-cli` installed with `cargo install --locked` into `/usr/local` (outside `CARGO_HOME`, which the registry volumes shadow).
  - trixie, not bookworm: the `wasm-bindgen` binary that dx downloads needs glibc 2.38 or newer (bookworm has 2.36).
  - `DX_VERSION` must equal the `dioxus` crate version (`=0.7.10` in `Cargo.toml`). dx 0.7.11 exists, but with the 0.7.10 crates it prints "dx and dioxus versions are incompatible" as an error on every run. dx also prints "A new dx version is available"; ignore it rather than running `dx self-update`.
  - The Tailwind CLI (`/usr/local/bin/tailwindcss`, v4.1.5: the version dx 0.7.10 downloads, checked against the release's SHA-256 sums) for `make css`. Upgrade it together with dx.
  - `cargo-deny` (`CARGO_DENY_VERSION`) for `make audit`.
- Compose services:
  - `web`: `dx serve --package web --platform web --addr 0.0.0.0 --port 3008`. dx builds the server binary and the wasm client, serves both on port 3008 (its dev server proxies to the app server inside the container), and rebuilds or hot-reloads on file changes. File watching works through the macOS bind mount.
  - `postgres`: PostgreSQL 17, host port 5439, database `sandbox_dioxus_development` (`DATABASE_URL` of `web`). The server applies pending migrations at startup.
  - `postgres-test` (profile `test`): throwaway database server on tmpfs, no host port (tests run in a container).
  - `test` (profile `test`): runs `make` targets against `postgres-test` (`TEST_DATABASE_URL`): `make test` by default (`docker compose --profile test run --rm test`), `make check` with `... run --rm test check`, one crate with `... run --rm test test ARGS="-p api"`.
    - `DIOXUS_PUBLIC_PATH=/opt/dioxus-test-public`: the Dioxus server reads its static files from a `public` directory next to the executable (where dx puts the bundle) or from this variable, and panics when the directory is missing. Tests run outside dx, so `Dockerfile.dev` creates this empty directory for them.
  - `openapi`: Swagger UI on host port 8084. Its nginx template (`docker/openapi.conf.template`, from `sandbox-swift-axum`) proxies `/api/` to `web:3008`. The `openapi/` directory is mounted, not the file, so an editor replacing `openapi.yaml` is picked up.
- Named volumes: `cargo_registry`, `cargo_git`, `target` (`/app/target`; keeps build output out of the slow bind mount), `dx_tools` (`/root/.local/share/.dx`: the wasm-bindgen, esbuild, and Tailwind CLI binaries dx downloads on first use), `postgres_data`.
- `Makefile`: commands that run inside the container (`docker compose run --rm --no-deps web make <target>`; drop `--no-deps` for the targets that need the development database; `test` and `check` run in the `test` service):
  - `check`: `css`, `fmt-check`, `lint`, `test`, `audit`, in that order (see Quality checks).
  - `css`: generates `packages/web/assets/tailwind.css` with the Tailwind CLI.
  - `fmt` / `fmt-check`: `cargo fmt` + `dx fmt` (RSX), or their `--check` form.
  - `lint`: clippy with `-D warnings`, natively for the workspace with all targets and `web/server`, and for `web` on wasm32.
  - `audit`: `cargo deny check` (`deny.toml`).
  - `check-targets`: cargo check for the native crates, the server build, and the wasm client (quicker than `lint`).
  - `test`: `cargo test --workspace --features web/server`, or `ARGS` instead.
  - `bundle`: the release build (see Release build).
  - `api`: the API alone (`cargo run -p api`, port 3009, no pages); useful to check that the crate still works on its own.
  - `seed`: the sample tasks (`api/src/bin/seed.rs`; skips titles that exist).
  - `migration NAME=<name>`: Toasty's migration generator (see Migrations).

## Workspace structure

```
packages/
  api      axum + Toasty JSON API (server only), copied from sandbox-swift-axum
  shared   API request / response types, task statuses and labels, client-side validation (server-free, also built for wasm)
  client   reqwest-based typed client for /api (fetch in the browser), ApiError
  ui       routes, layout, pages, components, confirmation dialog, Tailwind class sets
  web      the Dioxus fullstack app: launches the wasm client, or (feature `server`) serves the pages plus the API router
  mobile   no crate: AGENTS.md / CLAUDE.md on the iOS app that was set aside
  test-server  test helper (dev-dependency of client and ui): the api router on a random port with a fresh database
```

- Why plain axum routes and no server functions: the API is a public JSON API with the exact contract of `sandbox-swift-axum` (status codes, error bodies), callable by curl, Swagger UI, or other clients. The UI calls it through `client` like any other client.
- Why `shared` / `client` are separate from `ui`: their integration tests run natively without a browser, and they can be reused by later clients.
- `web/src/main.rs`:
  - feature `server`: `dioxus::serve(|| async { Ok(dioxus::server::router(App).merge(server::api_router().await?)) })`. `dioxus::server::router` sets up SSR, assets, and dev tooling; the API routes are merged into the same axum `Router`. Only `web`'s `server` feature depends on `api`, so the wasm client never compiles it.
  - otherwise: `dioxus::launch(App)` (the wasm client).
  - `App` provides the `ApiClient` context (base URL: the page's origin in the browser; `http://127.0.0.1:$PORT` during server rendering) and renders `ui::App`.
- `web/src/server.rs`: `api_router()` reads `api::config::Config` (only `DATABASE_URL` matters here; Dioxus picks the address and port), connects, applies migrations, and returns `api::app::router`. It does not call `api::logging::init`: Dioxus installs its own `tracing` subscriber first, and a second global subscriber panics. API logs (Toasty, `TraceLayer`) therefore go through the Dioxus logger as plain text, not JSON lines.
  - Its tests build the same merged router with `tower::ServiceExt::oneshot`: `/api` routes and the JSON 404 for unknown `/api` paths win over the Dioxus catch-all, and pages are still server-rendered.
- `shared`:
  - `Task`, `TaskStatus` (API values `TODO` / `IN_PROGRESS` / `DONE`, labels "To do" / "In progress" / "Done"), `TaskPriority` (not shown), `CreateTask`, `UpdateTask` (partial; `description: Some(None)` sends `null`), `ValidationIssue`, `ErrorBody`, `Health`. Timestamps stay strings: the UI does not show them.
  - `validation`: `TaskFormValues` with `validate()` (the API's rules and messages: trimmed, required title of at most 200 characters, description of at most 2000, counted in characters), `to_create()` (a blank description is left out) and `to_update()` (a blank description is sent as `null`), and `messages_for(issues, field)`.
- `client`: `ApiClient` with `list_tasks`, `get_task`, `create_task`, `update_task`, `delete_task`, `health`. `ApiError` classifies failures: `NotFound` (any 404), `Validation(issues)` (400 with issues), `Http { status, message }` (other statuses, such as 400 "Malformed JSON" or 500), `Transport`, `Decoding`. Task ids come from the page URL, so they are percent-encoded as one path segment.
- `ui/src/routes.rs`: `Route`: `/` (`TaskList`), `/tasks/new` (`NewTask`), `/tasks/:id` (`TaskDetail`), `/tasks/:id/edit` (`EditTask`) inside `AppLayout`, and a catch-all `NotFound` without the layout. The catch-all makes route parsing infallible, so the code that `#[derive(Routable)]` generates for parse errors is unreachable; the module allows `unreachable_code` for that.
- `ui/src/pages/`: one component per route, ported from `sandbox-go-nuxtjs` `pages/`. `ui/src/components/`: `page.rs` (`PageTitle`, `PageContent`, `PageHeader`, `BackLink`), `feedback.rs` (`AlertMessage`, `ErrorMessage` with optional Retry, `LoadingState`), `tasks.rs` (`StatusBadge`, `TaskRow`, `DeleteTaskButton`, `TaskForm`, `TaskNotFound`), `confirm.rs`, `layout.rs`, `icons.rs`.
- Page titles: each page renders `PageTitle` ("<page> | Task Manager", or "Task Manager" for the list and while loading), like the `titleTemplate` of `sandbox-go-nuxtjs`.
- `ui/src/classes.rs`: button / field / card class sets ported from `sandbox-go-nuxtjs` `utils/ui.ts`. There is no tailwind-merge: pick a variant or size instead of passing conflicting classes. Tailwind scans the Rust sources, so every class must appear as a complete literal.
- `ui/src/components/icons.rs`: the few lucide icons as inline SVG (no icon crate).

## API (`packages/api`)

Copied from `sandbox-swift-axum`'s `api/` at commit `ab192b3` (`git archive ab192b3 api`); see its AGENTS.md for the full description. In short:

- `app.rs` (`router(AppState)`: `/api/health`, `/api/tasks`, JSON 404, request ID and trace layers), `config.rs`, `state.rs` (`AppState { db }`), `db.rs` (models, `connect`, embedded `MIGRATIONS`, `migrate`), `error.rs` (`AppError` and the JSON error bodies), `json.rs` (`JsonBody`), `tasks/` (model, validation, response, handlers, routes), `logging.rs`, `main.rs` (standalone server).
- The contract is `openapi/openapi.yaml`: `GET/POST /api/tasks`, `GET/PUT/DELETE /api/tasks/{id}` (update is `PUT` with a partial body), 400 `{ error, issues }` for validation, 404 "Task not found" (also for non-UUID ids).
- `tests/`: `TestApp::new()` creates a fresh `test_<uuid>` database on `postgres-test` per test, so tests run in parallel without cleanup. `toasty_capabilities.rs` pins the Toasty behavior the API relies on.

Changes from the copy (keep them small, so later copies from `sandbox-swift-axum`, such as authentication, apply cleanly):

- `Cargo.toml`: dependencies from `[workspace.dependencies]`, `[lints] workspace = true`, `default-run = "api"`. No own `Cargo.lock` or `Dockerfile.dev`.
- `app.rs`: the JSON 404 fallback is set on the `/api` router, not on the outer one. Merged into the Dioxus router, an outer fallback would take over every page path; this way only unknown `/api/*` paths get the JSON 404, and page paths fall through to Dioxus.
- `config.rs`: default `PORT` 3009 (the standalone server; 3008 is the web app).
- `logging.rs`: service name `sandbox-dioxus-api`, and a note that `web` does not call `init`.
- `bin/toasty.rs`: the migration directory is resolved from `CARGO_MANIFEST_DIR`, so the CLI works from the workspace root.
- `bin/seed.rs` (new): the three sample tasks of the other sandboxes, adapted from `bin/users.rs seed` at `03654e6` without owners.

## Toasty

From `sandbox-swift-axum`'s AGENTS.md (`ab192b3`), with paths and commands adapted. Rows that mention users, owners, or refresh tokens describe what the later authentication phase uses.

Toasty (`=0.11.0`, features `postgresql`, `migration`, `jiff`) is the ORM. It is pre-1.0 and its minor releases break APIs, so the version is pinned exactly. Upgrade it in a dedicated change and run `tests/toasty_capabilities.rs` first.

`tests/toasty_capabilities.rs` pins down what the API relies on (Phase 0 spike, all verified on PostgreSQL 17):

| Capability | Result | How we use it |
| --- | --- | --- |
| UUID primary keys | `#[key] #[auto] id: toasty::stmt::Uuid` generates UUID v7 in the app (`UUID` column) | All tables |
| Timestamps | `#[auto] created_at` / `updated_at: jiff::Timestamp` become `TIMESTAMPTZ(6)`; `updated_at` is refreshed on every update; jiff serializes RFC 3339 with `Z` | Task / user timestamps |
| String enums | `#[derive(toasty::Embed)]` with `#[column(rename_all = "SCREAMING_SNAKE_CASE", type = varchar(20))]` on the enum stores `TODO` / `IN_PROGRESS` / `DONE` in a `VARCHAR(20)` column, not a PostgreSQL enum type | `Task.status` (and later `User.role`) |
| Composite uniqueness | No struct-level `#[unique(a, b)]` for models; a composite key `#[key(provider, subject)]` gives the same guarantee and a `get_by_provider_and_subject` lookup | `user_identities` |
| Relations | `#[belongs_to(key = owner_id, references = id)]` + `#[has_many(pair = owner)]` when the relation is not named after the model | `Task.owner` |
| Scoped, ordered queries | `Task::filter_by_owner_id(id).order_by(Task::fields().created_at().desc())`, `Task::all()` | `visible_to` |
| Not found | `get_by_*` returns an error with `is_record_not_found()` | 404 mapping |
| Transactions | `db.transaction()`; rolled back on drop, `commit()` to keep | Refresh-token rotation |
| Raw SQL | `toasty::sql::statement(..).bind(..)` returns affected rows; `toasty::sql::query` returns dynamic rows; PostgreSQL placeholders `$1` | Conditional updates, constraints |
| CHECK constraints | Not modeled by Toasty. Added with SQL, they are enforced | Hand-edited migrations |
| Foreign keys, column defaults | **Not generated.** Toasty emits neither `REFERENCES` nor `DEFAULT` | Hand-edited migrations |
| Constraint violations | Unique / CHECK violations surface as a generic driver error (`db error: ERROR: duplicate key ...`); there is no typed "unique violation" | Check for conflicts before inserting, treat the error as a fallback 500 / 409 |

### Migrations

- `packages/api/db/` holds `history.toml`, `migrations/NNNN_<name>.sql`, and `snapshots/NNNN_snapshot.toml`. Commit all three.
- Workflow after changing a model (or adding one to `db::models()`):
  1. `docker compose run --rm web make migration NAME=<name>` (`cargo run -p api --bin toasty -- migration generate --name <name>`). It diffs `db::models()` against the latest snapshot (no database changes) and writes the next migration, snapshot, and history entry. It asks interactively when a drop + add could be a rename.
  2. Append what Toasty does not generate (CHECK constraints, foreign keys, extra indexes) to the new SQL file, each statement after a `-- #[toasty::breakpoint]` line. Keep CHECK constraints in sync with `packages/api/src/tasks/validation.rs`.
  3. Restart the web server (`docker compose restart web`; dx may not notice a change that is only in `db/`): `db::migrate` applies pending migrations on startup.
- Checksums are off (Toasty's default), so editing the generated SQL is allowed. Never edit a migration that has already been applied anywhere; generate a new one.
- `db::MIGRATIONS` embeds the directory at compile time (`toasty::embed_migrations!("db")`). `MigrationSet::apply` records IDs in `__toasty_migrations` and runs each migration in its own transaction.
- `0000_create_tasks.sql` adds `tasks_title_length` (1–200 characters), `tasks_description_length` (≤ 2000), `tasks_status`, `tasks_priority`, and `index_tasks_by_created_at` (list order) by hand.
- Reset the development database by removing the `postgres_data` volume (README). Avoid `docker compose down -v`: it also deletes the cargo caches.
- Gotcha: table order in generated SQL is not stable between runs. It does not matter for a migration generated once, but do not diff regenerated output.
- Gotcha: `push_schema` fails when the tables exist. The capability tests drop their own prefixed tables first, because the `postgres-test` container outlives a test run while it is up.

## Data loading and rendering

- Pages load data with `use_resource` and the `ApiClient`. During server rendering the resource is still pending, so the HTML shows the loading state; after hydration the browser fetches the data (the same behavior as the `sandbox-go-nuxtjs` SPA). There are no hydration mismatches because the first client render is also the pending state.
  - Detail and edit pages wrap the closure in `use_reactive!(|id| ...)`, so a change of the `id` prop refetches.
  - Retry and the refresh after a delete call `resource.restart()`. The previous value stays until the new one arrives, so the list does not flash, and `resource.pending()` drives "Retrying…".
  - `ApiError::NotFound` renders `TaskNotFound` (inside the layout); any other error renders `ErrorMessage` with Retry.
- In development the wasm bundle takes a few seconds to load and hydrate.

## Forms and actions

- `TaskForm` serves both create (no `task`) and edit. It validates with `shared::validation` first, then sends the request itself and navigates to the task. API validation issues (400) are shown on the fields by `path`; other errors show the generic alert. On edit, a 404 calls `onmissing` and the page switches to "Task not found." (the task was deleted meanwhile).
- Invalid fields get `aria-invalid="true"` and `aria-describedby="task_<field>_error"`. The submit button is disabled while saving. The form has `novalidate` and calls `prevent_default()` on submit.
- Deleting: `DeleteTaskButton` awaits `Confirm::request(message)` and then calls `onconfirm`; the page performs the delete. A 404 on delete counts as done (already gone). Failures show "The task could not be deleted. Please try again.".
- Confirmation dialog (`components/confirm.rs`): `AppLayout` provides one `Confirm` context (a `Signal` holding the pending request with a `futures-channel` oneshot sender) and renders the one `<dialog>`. An effect calls `showModal()` / `close()` through `document::eval`, since Dioxus has no element method bindings. Escape fires `cancel` (`oncancel`), which answers `false`. A newer request drops the older sender, which resolves the older one to `false`.

## Tests

- `docker compose --profile test run --rm test` runs everything: `api` (copied tests), `shared` (validation, JSON shapes), `client` (against a real HTTP server from `test-server`), `ui` (pages rendered with `dioxus-ssr`), and `web` (the merged router).
- `ui/tests/pages.rs`: a harness component provides a `MemoryHistory` at the page's path and an `ApiClient` for a `test-server`, renders `ui::App` in a `VirtualDom`, and polls `wait_for_work()` until the data has loaded. It covers the empty list, rows, detail, missing tasks, both forms, and the unknown route. It cannot click: interaction (validation messages after submit, the dialog) is covered by the `shared` tests and checked in the browser.
- dioxus-ssr escapes `<` as `&#60;`, and the class lists contain `aria-invalid:` variants: assert on `aria-invalid="` when checking attributes.

## Styling

- Tailwind CSS v4 through dx: dx finds `packages/web/tailwind.css`, runs the Tailwind CLI (downloaded on first use), and writes `packages/web/assets/tailwind.css` (git-ignored), which `web` links with `asset!`.
- `packages/web/tailwind.css` imports Tailwind and `packages/ui/assets/theme.css` (the theme tokens of `sandbox-go-nuxtjs`), and scans `../ui/src` as well as its own sources.
- `asset!` checks at compile time that the file exists, so every build needs the generated CSS. `dx serve` and `dx bundle` create it; the `make` targets that compile (`check-targets`, `lint`, `test`) run `make css` first, so they work on a fresh checkout without dx. The file stays git-ignored: it is a build output.

## Quality checks

`docker compose --profile test run --rm test check` is the full gate (what CI would run; there is no CI in this sandbox):

1. `css`: generate the Tailwind output (needed to compile).
2. `fmt-check`: `cargo fmt --all --check` and `dx fmt --check`.
3. `lint`: clippy with `-D warnings`. The workspace lints (`Cargo.toml`) are `unsafe_code = "forbid"` and `clippy::all = "warn"`, so `-D warnings` makes clippy findings fail. The wasm pass catches code that only compiles for the browser (`#[cfg(target_arch = "wasm32")]` in `web`).
4. `test`: all tests (see Tests).
5. `audit`: cargo-deny with `deny.toml`:
   - `advisories`: RustSec vulnerabilities and unsound crates fail; unmaintained crates are reported for direct dependencies only. Fetches the advisory database, so it needs network access.
   - `licenses`: an allow list of the permissive licenses in the tree (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CDLA-Permissive-2.0 for webpki-roots, ...). Check a new license before adding it. The workspace crates are private and unlicensed.
   - `bans`: no wildcard version requirements (path dependencies excepted). Duplicate versions are allowed: Dioxus, axum, Toasty, and the copied API pull in several versions of some crates (e.g. tower-http 0.6 and 0.7), which this workspace cannot unify.
   - `sources`: crates.io only.

## Release build

- `make bundle` runs `dx bundle --package web --platform web --release --out-dir target/bundle`: the server binary (`target/bundle/server`, about 25 MB) and `target/bundle/public/` (`index.html` and hashed assets; the wasm is about 2.6 MB after `wasm-opt`, which dx downloads on first use). The make target clears `target/bundle` first, since dx does not remove the assets of earlier bundles.
- The server serves `public/` from the binary's directory (or `DIOXUS_PUBLIC_PATH`), listens on `IP`:`PORT` (default `127.0.0.1:8080`), and needs `DATABASE_URL`. It applies migrations at startup like the dev server. Checked in Phase 4: hydration, navigation, the confirmation dialog, `/api`, the 404 page, and the security headers work, and there is no CORS header (that comes from dx's dev proxy only).
- No production Dockerfile or deployment (out of scope).

## Security headers

- `web/src/server.rs` adds to every response (pages, assets, API), unless already set: `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `X-Frame-Options: DENY`, and `Content-Security-Policy: base-uri 'self'; form-action 'self'; frame-ancestors 'none'; object-src 'none'`. The `web` tests check them on a page, an API route, and both 404s.
- The CSP has no `script-src` / `style-src` (known limitation). The Dioxus client needs inline scripts (the hydration data and the wasm loader in the HTML), `eval` (`document::eval`, used by the confirmation dialog), and WebAssembly compilation (`'wasm-unsafe-eval'`). The dev server also injects hot-reload code. A `script-src` that allows all of that protects little; a nonce-based policy would need support from the Dioxus server.
- No HSTS: the app is served over plain HTTP here. Add it at the TLS terminator when deploying.

## Known behavior to revisit

- Unknown page paths return HTTP 404: `NotFound` calls `FullstackContext::commit_http_status` during server rendering (feature `ui/server`, which enables `dioxus/fullstack`). Missing task ids return 200, because their data (and so the 404 from the API) only arrives in the browser.

- `access-control-allow-origin: *` on responses through port 3008 comes from dx's development proxy, not from the app: the app server behind it (and the API's own router) sets no CORS headers. Nothing to change; a production build served without dx sends none.
- The wasm build pulls in `axum` and `tokio` (with `rt`) through `dioxus-fullstack` itself, not through this workspace's crates. Server-only crates of this workspace (`api`, Toasty) must stay out of the wasm dependency tree: check with `cargo tree -p web --features web --target wasm32-unknown-unknown`.
