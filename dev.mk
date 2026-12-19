PORT ?= 3000
SERVER_LOG ?= server.log

.PHONY: help fmt fmt-check lint check ci test build build-release migrate run stop clean

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}'

fmt: ## Format code
	cargo fmt

fmt-check: ## Check formatting (no auto-fix)
	cargo fmt --check

lint: ## Run clippy
	cargo clippy -- -D warnings

check: fmt lint test ## Full check (format → lint → test)

ci: fmt-check lint test build-release ## Reproduce CI locally (no auto-fix)

test: ## Run tests (usage: make -f dev.mk test [ARGS="--test api"])
	cargo test$(if $(ARGS), $(ARGS))

build: ## Build the project
	cargo build

build-release: ## Build in release mode
	cargo build --release

.env:
	cp .env.example .env

migrate: .env ## Run pending database migrations
	cargo run -- migrate

run: migrate ## Start server in background
	@SERVER_PORT=$(PORT) cargo run > $(SERVER_LOG) 2>&1 < /dev/null &
	@echo "Server starting on http://0.0.0.0:$(PORT)/todos (log: $(SERVER_LOG))"

stop: ## Stop the running server
	@pkill -x test-cekernel && echo "Server stopped" || echo "Server not running"

clean: ## Remove build artifacts
	cargo clean
