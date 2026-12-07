# Development commands. They run inside the dev container, e.g.
#   docker compose run --rm --no-deps web make check-targets
# (see README.md). The web server itself is the `web` Compose service.

.PHONY: help check-targets fmt

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  %-14s %s\n", $$1, $$2}'

check-targets: ## Type-check the native crates, the server build, and the wasm client
	cargo check --workspace --exclude web
	cargo check -p web --features server
	cargo check -p web --features web --target wasm32-unknown-unknown

fmt: ## Format Rust code and RSX
	cargo fmt --all
	dx fmt
