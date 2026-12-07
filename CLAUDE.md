# CLAUDE.md

@AGENTS.md

## Claude Code specific notes

- Run every Rust and dx command in the dev container, never on the host (the host has no Rust toolchain): `docker compose run --rm --no-deps web <command>`, e.g. `make check-targets`, `make fmt`, `cargo add ...`.
- Before reporting a change as done, run the full gate: `docker compose --profile test run --rm test check` (formatting, clippy native and wasm, tests, cargo-deny). Run `make fmt` first if formatting fails.
- The web server is the `web` service (`docker compose up -d web`); read its output with `docker compose logs web`. dx rebuilds on file changes, so there is no need to restart it after edits.
- In development the wasm client takes a few seconds to load. When checking a page in the browser, wait for hydration before judging client-side behavior (for example, the API status on the home page).
- Shared Claude Code settings live in `.claude/settings.json`; personal overrides go in `.claude/settings.local.json` (git-ignored).
