CONTRACT_PYTHON ?= python3

.PHONY: setup setup-from-example dev dev-down migrate seed test contract client-generate client-test web-dev web-check web-test test-frontend-smoke test-oidc-journey test-dev-stack test-backend-db scan-container-images

# Creates a private file only if it does not already exist.
setup:
	python3 scripts/init_local_env.py

# Fill only unchanged example passwords while preserving existing settings.
setup-from-example:
	python3 scripts/init_local_env.py --fill-placeholders

# Run the local API and frontend together; Ctrl-C stops both processes.
dev:
	python3 scripts/dev_stack.py

# Stops containers without deleting their persistent volumes.
dev-down:
	docker compose --env-file "$${SAAS_DEV_ENV_FILE:-.env}" -f infra/compose/compose.yaml -f infra/compose/identity.yaml down

# MIGRATION_DATABASE_URL must name the migration role, not the runtime role.
migrate:
	cargo run --locked -p saas-api --bin migrate

# Development Compose only; Core provisioning and login remain unimplemented.
seed:
	python3 scripts/seed_local.py

test:
	cargo test --workspace --locked
	python3 -m unittest discover -s scripts/tests

contract:
	$(CONTRACT_PYTHON) scripts/check_contract.py
	pnpm api:check

client-generate:
	pnpm api:generate

client-test:
	pnpm api:test

web-dev:
	pnpm web:dev

web-check:
	pnpm web:check

web-test:
	pnpm web:test

test-frontend-smoke:
	scripts/test-frontend-smoke.sh

test-oidc-journey:
	scripts/test-oidc-journey.sh

test-dev-stack:
	SAAS_TEST_STACK=full scripts/test-dev-backend.sh

test-backend-db:
	CONTRACT_PYTHON=$(CONTRACT_PYTHON) scripts/test-backend-db.sh

scan-container-images:
	scripts/scan-container-images.sh
