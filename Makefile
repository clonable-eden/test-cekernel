DEVCONTAINER = pnpm exec devcontainer
WORKSPACE = --workspace-folder .
DEV = $(DEVCONTAINER) exec $(WORKSPACE) make -f dev.mk
APP_PORT = 3000
PORT ?= $(APP_PORT)

.PHONY: help setup up down rebuild fmt lint check ci test build migrate run stop clean port shell exec

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}'

node_modules: package.json
	pnpm install
	@touch $@

setup: node_modules ## Install host dependencies (devcontainer CLI)

up: node_modules ## Start devcontainer (skip if already running)
	@if ! docker ps -q --filter "label=devcontainer.local_folder=$$(pwd)" | grep -q .; then \
		$(DEVCONTAINER) up $(WORKSPACE); \
	fi

down: ## Stop and remove devcontainer
	@CONTAINER=$$(docker ps -aq --filter "label=devcontainer.local_folder=$$(pwd)"); \
	if [ -n "$$CONTAINER" ]; then docker rm -f $$CONTAINER; else echo "No container found"; fi

rebuild: down ## Rebuild and start devcontainer from scratch
	$(DEVCONTAINER) up $(WORKSPACE) --build-no-cache

fmt: up ## Format code (delegates to dev.mk)
	$(DEV) fmt

lint: up ## Run clippy (delegates to dev.mk)
	$(DEV) lint

check: up ## Full check: format → lint → test (delegates to dev.mk)
	$(DEV) check

ci: up ## Reproduce CI locally (delegates to dev.mk)
	$(DEV) ci

test: up ## Run tests (usage: make test [ARGS="--test api"])
	$(DEV) test$(if $(ARGS), ARGS="$(ARGS)")

build: up ## Build (delegates to dev.mk)
	$(DEV) build

migrate: up ## Run pending database migrations (delegates to dev.mk)
	$(DEV) migrate

run: up ## Start server in background (usage: make run [PORT=3000])
	@CONTAINER=$$(docker ps -q --filter "label=devcontainer.local_folder=$$(pwd)"); \
	docker exec -d -w /workspaces/$$(basename $$(pwd)) $$CONTAINER make -f dev.mk run PORT=$(PORT)
ifeq ($(PORT),$(APP_PORT))
	@HOST_PORT=$$(docker port $$(docker ps -q --filter "label=devcontainer.local_folder=$$(pwd)") $(APP_PORT) 2>/dev/null | head -1); \
	echo "Server starting on http://$$HOST_PORT/todos"
else
	@echo "Server starting on port $(PORT) inside the container (only $(APP_PORT) is published to the host)"
endif

stop: up ## Stop the running server (delegates to dev.mk)
	$(DEV) stop

clean: up ## Remove build artifacts (delegates to dev.mk)
	$(DEV) clean

port: ## Show the host port mapped to the server
	@docker port $$(docker ps -q --filter "label=devcontainer.local_folder=$$(pwd)") $(APP_PORT) 2>/dev/null || echo "Container not running"

shell: up ## Open a shell inside devcontainer
	@CONTAINER=$$(docker ps -q --filter "label=devcontainer.local_folder=$$(pwd)"); \
	docker exec -it -w /workspaces/$$(basename $$(pwd)) $$CONTAINER bash

exec: up ## Run arbitrary command (usage: make exec CMD="cargo clippy"; write $$ for a literal $)
	$(DEVCONTAINER) exec $(WORKSPACE) $(CMD)
