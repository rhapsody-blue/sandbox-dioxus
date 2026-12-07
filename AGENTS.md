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
| 1 | `docs/ios.md`: why the iOS app was set aside with the current versions | Done |
| 2 | Copy the `api` crate from `sandbox-swift-axum` and serve it from the Dioxus server | |
| 3 | CRUD screens (`shared`, `client`, `ui`) and tests | |
| 4 | Quality checks (fmt, clippy for native and wasm, dependency audit), release build, docs | |
| 5 (later) | Authentication (from `sandbox-swift-axum` commit `03654e6`) | |

Out of scope: the iOS app (see [docs/ios.md](docs/ios.md): Dioxus 0.7 mobile crashes at launch with the iOS 27 SDK) and other mobile or desktop builds, Dioxus server functions, E2E tests, Git hooks, Dev Container, production Dockerfile and deployment, CI, `priority` / `dueDate` UI, paging and search.

## Runtime and dependencies

- Everything runs in Docker Compose; the host needs only Docker.
- `Dockerfile.dev` (image `sandbox-dioxus-dev`, shared by the Compose services that build Rust): `rust:1.100.1-trixie` plus `rustfmt`, `clippy`, the `wasm32-unknown-unknown` target, and `dioxus-cli` installed with `cargo install --locked` into `/usr/local` (outside `CARGO_HOME`, which the registry volumes shadow).
  - trixie, not bookworm: the `wasm-bindgen` binary that dx downloads needs glibc 2.38 or newer (bookworm has 2.36).
  - `DX_VERSION` must equal the `dioxus` crate version (`=0.7.10` in `Cargo.toml`). dx 0.7.11 exists, but with the 0.7.10 crates it prints "dx and dioxus versions are incompatible" as an error on every run. dx also prints "A new dx version is available"; ignore it rather than running `dx self-update`.
- Compose services:
  - `web`: `dx serve --package web --platform web --addr 0.0.0.0 --port 3008`. dx builds the server binary and the wasm client, serves both on port 3008 (its dev server proxies to the app server inside the container), and rebuilds or hot-reloads on file changes. File watching works through the macOS bind mount.
  - `postgres`: PostgreSQL 17, host port 5439, database `sandbox_dioxus_development`. Not used by the code until Phase 2.
  - `postgres-test` (profile `test`): throwaway database server on tmpfs, no host port (tests run in a container).
  - `openapi`: Swagger UI on host port 8084. Its nginx template (`docker/openapi.conf.template`, from `sandbox-swift-axum`) proxies `/api/` to `web:3008`. The `openapi/` directory is mounted, not the file, so an editor replacing `openapi.yaml` is picked up.
- Named volumes: `cargo_registry`, `cargo_git`, `target` (`/app/target`; keeps build output out of the slow bind mount), `dx_tools` (`/root/.local/share/.dx`: the wasm-bindgen, esbuild, and Tailwind CLI binaries dx downloads on first use), `postgres_data`.
- `Makefile`: commands that run inside the container (`docker compose run --rm --no-deps web make <target>`): `check-targets` (cargo check for the native crates, the server build, and the wasm client), `fmt` (`cargo fmt` + `dx fmt`).

## Workspace structure

```
packages/
  shared   types shared by the server-free crates (Health for now; Task, statuses, client-side validation in Phase 3)
  client   reqwest-based typed client for /api (fetch in the browser), ApiError
  ui       routes, layout, pages, components, Tailwind class sets
  web      the Dioxus fullstack app: launches the wasm client, or (feature `server`) serves the pages plus the API router
```

`api` (Phase 2) joins as a server-only crate.

- Why plain axum routes and no server functions: the API is a public JSON API with the exact contract of `sandbox-swift-axum` (status codes, error bodies), callable by curl, Swagger UI, or other clients. The UI calls it through `client` like any other client.
- Why `shared` / `client` are separate from `ui`: their integration tests run natively without a browser, and they can be reused by later clients.
- `web/src/main.rs`:
  - feature `server`: `dioxus::serve(|| async { Ok(dioxus::server::router(App).merge(server::api_router())) })`. `dioxus::server::router` sets up SSR, assets, and dev tooling; the API routes are merged into the same axum `Router`.
  - otherwise: `dioxus::launch(App)` (the wasm client).
  - `App` provides the `ApiClient` context (base URL: the page's origin in the browser; `http://127.0.0.1:$PORT` during server rendering) and renders `ui::App`.
- `web/src/server.rs`: placeholder `/api/health`, replaced by the `api` crate in Phase 2.
- `ui/src/routes.rs`: `Route` (`/` inside `AppLayout`, a catch-all `NotFound` without the layout). The catch-all makes route parsing infallible, so the code that `#[derive(Routable)]` generates for parse errors is unreachable; the module allows `unreachable_code` for that.
- `ui/src/classes.rs`: button / field / card class sets ported from `sandbox-go-nuxtjs` `utils/ui.ts`. There is no tailwind-merge: pick a variant or size instead of passing conflicting classes. Tailwind scans the Rust sources, so every class must appear as a complete literal.
- `ui/src/components/icons.rs`: the few lucide icons as inline SVG (no icon crate).

## Data loading and rendering

- Pages load data with `use_resource` and the `ApiClient`. During server rendering the resource is still pending, so the HTML shows the loading state; after hydration the browser fetches the data (the same behavior as the `sandbox-go-nuxtjs` SPA). There are no hydration mismatches because the first client render is also the pending state.
- In development the wasm bundle takes a few seconds to load and hydrate.
- `document::eval` can call `showModal()` / `close()` on a `<dialog>` (checked in Phase 0); the confirmation dialog in Phase 3 relies on it.

## Styling

- Tailwind CSS v4 through dx: dx finds `packages/web/tailwind.css`, runs the Tailwind CLI (downloaded on first use), and writes `packages/web/assets/tailwind.css` (git-ignored), which `web` links with `asset!`.
- `packages/web/tailwind.css` imports Tailwind and `packages/ui/assets/theme.css` (the theme tokens of `sandbox-go-nuxtjs`), and scans `../ui/src` as well as its own sources.
- `asset!` checks at compile time that the file exists, so `cargo check` needs the generated CSS. `dx serve` creates it; a fresh checkout must run `dx serve` (or the Tailwind CLI) before `make check-targets`. Phase 4 decides how `make check` handles this.

## Known behavior to revisit

- Unknown page paths render "Page not found" with HTTP status 200 (server rendering does not set 404 yet).
- Responses from the Dioxus server, including `/api/*`, carry `access-control-allow-origin: *`. Phase 2 finds where it comes from and decides whether to keep it.
- The wasm build pulls in `axum` and `tokio` (with `rt`) through `dioxus-fullstack` itself, not through this workspace's crates. Server-only crates of this workspace (`api`, Toasty) must stay out of the wasm dependency tree: check with `cargo tree -p web --features web --target wasm32-unknown-unknown`.
