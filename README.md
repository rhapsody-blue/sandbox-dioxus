# sandbox-dioxus

A task management demo built with [Dioxus](https://dioxuslabs.com) 0.7 fullstack: one Rust workspace serves the web pages (server-side rendered, then hydrated by a wasm client) and a public JSON API under `/api` from the same origin.

Screens: task list, create, detail, edit, and delete with a confirmation dialog (the same features as the other task sandboxes). An iOS build was tried and set aside: with Dioxus 0.7 and the iOS 27 SDK the app crashes at launch. See [packages/mobile/AGENTS.md](packages/mobile/AGENTS.md) for the details, the options, and how to pick it up again. How the code is organized, and why, is in [AGENTS.md](AGENTS.md).

## Requirements

- Docker Desktop (or another Docker Compose-compatible engine). The host needs no Rust toolchain: Rust 1.100.1, the wasm target, dx (dioxus-cli) 0.7.10, the Tailwind CLI, and cargo-deny are in the dev image (`Dockerfile.dev`).

## Start

```sh
docker compose up --build
```

Then add the sample tasks (three tasks; running it again skips the ones that exist):

```sh
docker compose run --rm web make seed
```

| URL | What |
| --- | --- |
| <http://localhost:3008> | Web app (`dx serve`; rebuilds and hot-reloads on source changes) |
| <http://localhost:3008/api/tasks> | JSON API (`/api/health`, `/api/tasks`), served by the same server |
| <http://localhost:8084> | Swagger UI for `openapi/openapi.yaml` ("Try it out" goes through its own `/api` proxy) |
| `localhost:5439` | PostgreSQL (`postgres` / `postgres`, database `sandbox_dioxus_development`) |

The first start builds the dev image and the whole workspace, which takes several minutes; later starts reuse the cached crates and build output (named volumes). In development the wasm client takes a few seconds to load, so the page first shows its server-rendered state.

## Commands

Everything runs in the dev container. `make help` lists the targets:

```sh
docker compose run --rm --no-deps web make help
```

### Checks and tests

All checks (formatting, clippy for the server and the wasm client, tests, dependency audit). They run in the `test` service, which starts a throwaway PostgreSQL on tmpfs:

```sh
docker compose --profile test run --rm test check
```

Only the tests (add `ARGS="-p ui"` after `test` for one crate):

```sh
docker compose --profile test run --rm test
```

Stop the test database afterwards:

```sh
docker compose --profile test down
```

Format the code (Rust and RSX):

```sh
docker compose run --rm --no-deps web make fmt
```

### Database

The server applies pending migrations when it starts. After changing a Toasty model, generate a migration, review the SQL in `packages/api/db/migrations/`, then restart `web` to apply it (details in `AGENTS.md`):

```sh
docker compose run --rm web make migration NAME=add_something
```

```sh
docker compose restart web
```

### Release build

Builds the optimized server binary and the wasm client into `target/bundle` (`server` plus `public/`) in the `target` volume:

```sh
docker compose run --rm --no-deps web make bundle
```

Run it on <http://localhost:3010> (the binary serves `public/` from its own directory):

```sh
docker compose run --rm -p 3010:8080 -e IP=0.0.0.0 --entrypoint /app/target/bundle/server web
```

### API alone

The API can also run without the pages, on port 3009 inside the container:

```sh
docker compose run --rm web make api
```

## Environment variables

| Variable | Used by | Default |
| --- | --- | --- |
| `DATABASE_URL` | the web server, `make api`, `make seed`, `make migration` | set by `compose.yaml` |
| `IP`, `PORT` | the web server (address and port; dx sets them in development) | `127.0.0.1`, `8080` |
| `PORT`, `LOG_LEVEL` | `make api` (the standalone API) | `3009`, `info` |
| `TEST_DATABASE_URL` | tests (each test creates its own database there) | set for the `test` service |
| `DIOXUS_PUBLIC_PATH` | the web server's static files, if not next to the binary | set for the `test` service |

## Ports

| Port | Service |
| --- | --- |
| 3008 | `web` (dx serve: pages and `/api`) |
| 5439 | `postgres` |
| 8084 | `openapi` (Swagger UI) |
| 3009 | `make api`, inside the container only |
| 3010 | the release build, when started as above |

## Resetting

Stop everything with `docker compose down`. To reset the database, remove only its volume (`docker volume rm sandbox-dioxus_postgres_data`); `docker compose down -v` would also delete the crate and build caches.
