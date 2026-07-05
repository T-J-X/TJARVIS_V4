dev-up:
	docker compose -f infra/docker/docker-compose.dev.yml up -d

dev-down:
	docker compose -f infra/docker/docker-compose.dev.yml down

db-reset:
	docker compose -f infra/docker/docker-compose.dev.yml down -v
	docker compose -f infra/docker/docker-compose.dev.yml up -d postgres redis

migrate:
	cargo run --package tjarvis-db --bin tjarvis-db-migrate || true

test:
	cargo test --workspace

test-rust:
	cargo test --workspace

test-dashboard:
	pnpm --dir apps/dashboard run lint

lint:
	cargo fmt --all --check
	pnpm --dir apps/dashboard run lint

fmt:
	cargo fmt --all

seed:
	true

compile-runtime-config GUILD_ID:
	@echo "compile runtime config for guild: $(GUILD_ID)"
