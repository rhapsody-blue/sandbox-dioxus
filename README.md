# sandbox-dioxus

A task management demo built with [Dioxus](https://dioxuslabs.com) 0.7 fullstack: one Rust workspace serves the web pages (server-side rendered, then hydrated by a wasm client) and a public JSON API under `/api` from the same origin.

Screens: task list, create, detail, edit, and delete with a confirmation dialog (the same features as the other task sandboxes). Remaining work is in the roadmap in `AGENTS.md`. An iOS build was tried and set aside: with Dioxus 0.7 and the iOS 27 SDK the app crashes at launch. See [docs/ios.md](docs/ios.md) for the details and the options.

## Requirements

- Docker Desktop (or another Docker Compose-compatible engine). The host needs no Rust toolchain.

## Start

```sh
docker compose up --build
```

| URL | What |
| --- | --- |
| <http://localhost:3008> | Web app (`dx serve`; rebuilds and hot-reloads on source changes). Run `make seed` (below) for sample tasks |
| <http://localhost:3008/api/tasks> | JSON API (`/api/health`, `/api/tasks`), served by the same server |
| <http://localhost:8084> | Swagger UI for `openapi/openapi.yaml` ("Try it out" goes through its own `/api` proxy) |
| `localhost:5439` | PostgreSQL (`postgres` / `postgres`, database `sandbox_dioxus_development`) |

The first start builds the dev image and the whole workspace, which takes several minutes; later starts reuse the cached crates and build output (named volumes). In development the wasm client takes a few seconds to load, so the page first shows its server-rendered state.

## Commands

Commands run in the dev container (`make help` lists the targets):

```sh
docker compose run --rm --no-deps web make check-targets
```

```sh
docker compose run --rm --no-deps web make fmt
```

Sample data (three tasks; running it again skips the ones that exist):

```sh
docker compose run --rm web make seed
```

Tests (starts a throwaway PostgreSQL on tmpfs; stop it afterwards with `docker compose --profile test down`):

```sh
docker compose --profile test run --rm test
```

After changing a Toasty model, generate a migration, review the SQL in `packages/api/db/migrations/`, then restart `web` to apply it (details in `AGENTS.md`):

```sh
docker compose run --rm web make migration NAME=add_something
```

The API can also run alone, without the pages, on port 3009 inside the container:

```sh
docker compose run --rm web make api
```

## Ports

| Port | Service |
| --- | --- |
| 3008 | `web` (dx serve: pages and `/api`) |
| 5439 | `postgres` |
| 8084 | `openapi` (Swagger UI) |

## Resetting

Stop everything with `docker compose down`. To reset the database, remove only its volume (`docker volume rm sandbox-dioxus_postgres_data`); `docker compose down -v` would also delete the crate and build caches.
