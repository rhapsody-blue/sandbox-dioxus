# Development commands. They run inside the dev container, e.g.
#   docker compose run --rm --no-deps web make check-targets
# (see README.md). The web server itself is the `web` Compose service.
# `make test` and `make check` need the test database, so they run in the
# `test` service: `docker compose --profile test run --rm test [check]`.

.PHONY: help check css fmt fmt-check lint audit check-targets test bundle api seed migration

CLIPPY_NATIVE = cargo clippy --workspace --all-targets --features web/server -- -D warnings
CLIPPY_WASM = cargo clippy -p web --features web --target wasm32-unknown-unknown -- -D warnings

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  %-14s %s\n", $$1, $$2}'

check: css fmt-check lint test audit ## Everything CI would run: formatting, clippy (native and wasm), tests, audit

css: ## Generate packages/web/assets/tailwind.css (dx does this too; `asset!` needs the file to compile)
	cd packages/web && tailwindcss --input tailwind.css --output assets/tailwind.css

fmt-check: ## Check formatting of Rust code and RSX without changing files
	cargo fmt --all --check
	dx fmt --check

lint: css ## Clippy with warnings as errors, for the native crates (tests included) and the wasm client
	$(CLIPPY_NATIVE)
	$(CLIPPY_WASM)

audit: ## cargo-deny: RustSec advisories, licenses, duplicate versions, crate sources (deny.toml)
	cargo deny --workspace --all-features check

check-targets: css ## Type-check the native crates, the server build, and the wasm client
	cargo check --workspace --exclude web
	cargo check -p web --features server
	cargo check -p web --features web --target wasm32-unknown-unknown

fmt: ## Format Rust code and RSX
	cargo fmt --all
	dx fmt

# The `server` feature of `web` builds its merged-router tests.
TEST_ARGS = --workspace --features web/server

test: css ## Run the tests (ARGS="-p ui" for a subset; needs TEST_DATABASE_URL)
	cargo test $(or $(ARGS),$(TEST_ARGS))

bundle: ## Release build into target/bundle: `server` binary + `public/` (run it with DATABASE_URL, IP, PORT)
	rm -rf target/bundle
	dx bundle --package web --platform web --release --out-dir target/bundle

api: ## Run the API alone on PORT (default 3009), without the pages
	cargo run -p api

seed: ## Insert the sample tasks into DATABASE_URL (skips titles that exist)
	cargo run -p api --bin seed

migration: ## Generate a Toasty migration from the models: make migration NAME=add_something
	@test -n "$(NAME)" || { echo "usage: make migration NAME=<name>"; exit 1; }
	cargo run -p api --bin toasty -- migration generate --name $(NAME)
