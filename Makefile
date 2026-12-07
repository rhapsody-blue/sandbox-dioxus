# Development commands. They run inside the dev container, e.g.
#   docker compose run --rm --no-deps web make check-targets
# (see README.md). The web server itself is the `web` Compose service.

.PHONY: help check-targets fmt test api seed migration

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  %-14s %s\n", $$1, $$2}'

check-targets: ## Type-check the native crates, the server build, and the wasm client
	cargo check --workspace --exclude web
	cargo check -p web --features server
	cargo check -p web --features web --target wasm32-unknown-unknown

fmt: ## Format Rust code and RSX
	cargo fmt --all
	dx fmt

test: ## Run all tests (needs TEST_DATABASE_URL; use `docker compose --profile test run --rm test`)
	cargo test --workspace --features web/server

api: ## Run the API alone on PORT (default 3009), without the pages
	cargo run -p api

seed: ## Insert the sample tasks into DATABASE_URL (skips titles that exist)
	cargo run -p api --bin seed

migration: ## Generate a Toasty migration from the models: make migration NAME=add_something
	@test -n "$(NAME)" || { echo "usage: make migration NAME=<name>"; exit 1; }
	cargo run -p api --bin toasty -- migration generate --name $(NAME)
