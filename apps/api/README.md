# API scaffold

This is an incomplete Slice 0 scaffold. `GET /health/live` reports process
liveness and does not check dependencies. `GET /health/database` checks only
PostgreSQL connectivity. The operational contract is in
`contracts/openapi/slice-0.yaml`; automated document and response checks exist,
while broader contract review remains outstanding. The development-only
`GET /api/v1/auth/callback` validates parameter shape and fails closed: it returns
400 for malformed parameters and 503 otherwise. It does not validate OIDC state,
exchange a code or create a session. There are no functional authentication or
tenant APIs yet.

Run `APP_ENV=development cargo run -p saas-api --bin saas-api` and request `http://127.0.0.1:3000/health/live`.
`API_PORT` changes the port; the listener is restricted to loopback until a
verified host-routing edge exists. The process is not a deployment-ready
service. Missing, staging, production and invalid `APP_ENV` values fail at
startup; deployed environments are not implemented. Run `cargo fmt --all -- --check` and `cargo test` for local checks.
The checked-in Cargo.lock records the resolved dependency versions.

Startup validates the statically registered module graph, including missing or
duplicate providers and dependency cycles. The operational foundation, initial
Core storage and fail-closed auth callback scaffold are registered today. Routes and migrations are installed only from validated
registered components. The foundation retains its original `public` migration
ledger; other modules use private per-module ledger schemas and their migration
SQL must qualify object names with their owning schema. Omitting a module does
not remove its ledger or data. A failed migration must discard its dedicated
database connection because SQLx may retain its advisory lock on an error.
Core services, optional modules and product-level
minimal/full composition tests remain unimplemented. Test manifests are fixtures
and do not enable those modules.

For an isolated development PostgreSQL instance, run `make setup` to create a
private `.env` with new local-only secrets. This refuses to overwrite an existing
file; `.env.example` also documents the settings. If an older `.env` has no
`APP_ENV`, add `APP_ENV=development` without replacing its existing secrets. Run `docker compose --env-file .env -f
infra/compose/compose.yaml up -d`. The database volume persists across restarts.
Bootstrap creates separate `saas_migration` and `saas_runtime` roles only on
first initialization. Changing passwords in `.env` does not update an existing
database: manage role credentials explicitly, and never delete an existing volume
without an intentional data-removal decision.

Set `MIGRATION_DATABASE_URL` to the migration role's PostgreSQL URL and run
`cargo run -p saas-api --bin migrate`. Set `DATABASE_URL` to the runtime role's
URL when starting the API. `GET /health/database` checks only whether that role
can query the database; it is not a whole-service readiness check. Run
`scripts/test-backend-db.sh` for an isolated disposable PostgreSQL integration
and live OpenAPI response check. This includes a fresh migration and an upgrade
from the first foundation migration while preserving fixture data. The second
migration revokes public access to the foundation schema; future runtime access
must be granted explicitly. A rollback of that privilege change requires an
intentional reviewed grant, not deletion of the schema or an automatic data purge.
Install the Python dependencies first with
`python -m pip install -r scripts/requirements-contract.txt` in a virtual
environment, or set `CONTRACT_PYTHON` to that environment's Python executable.
Run `make contract` for contract and client checks, `make migrate` for migrations,
and `make test` for Rust tests. `make contract` also checks generated TypeScript
client drift and requires the pinned Node/pnpm toolchain; see
[`packages/api-client/README.md`](../../packages/api-client/README.md). With the local Compose database running and its
migrations applied, run `make seed` from another terminal. It inserts two synthetic
users and two tenant records with Owner memberships only when no conflicting seed
records exist; repeating it preserves existing data. Seeded tenants stay in
`provisioning` because the Core lifecycle executor is not implemented, and users
are not linked to Rauthy identities or able to log in. Runtime access to this
initial Core storage is denied until authorization is implemented. The command
refuses non-development settings, non-loopback database hosts, a different database
name or migration role. It must never be used for production data.
Never use these development settings in staging or production.

`scripts/scan-secrets.sh` scans a temporary snapshot of tracked and non-ignored
working-tree files with a pinned Gitleaks container, without container network
access and with findings redacted. It does not scan Git history or ignored files.
`scripts/test-secret-scanner.sh` checks that a synthetic credential is detected.
CI also defines a RustSec `cargo-audit` job for `Cargo.lock`; an advisory database
update requires network access.

To start the current backend together, run `make setup` once and then `make dev`.
This starts the application PostgreSQL and Rauthy demo, waits for
local identity discovery, runs migrations as the migration role, and launches the
API with the runtime role. It currently starts no frontend, login flow or seed
data. `Ctrl-C` stops the API; `make dev-down` stops the containers without deleting
their volumes. The optional `SAAS_DEV_ENV_FILE` selects a different environment
file. Both the development command and `scripts/test-dev-backend.sh` need port
8443 available on localhost for the identity demo.

For a separate optional identity experiment, fill the `SAAS_DEV_IDP_*` entries
in `.env` with new local-only secrets, then run `docker compose --env-file .env
-f infra/compose/identity.yaml up -d`. This starts the pinned Rauthy **local demo**
on `https://localhost:8443` with a self-signed certificate and its own PostgreSQL
volume. Preserve the encryption key and database passwords across restarts; the
initialization script runs only for an empty database. This demo is not the BFF,
is not suitable for deployed environments and does not prove login compatibility.
`scripts/test-identity-compose.sh` uses a separate temporary project and volume.

`scripts/spike-rauthy-oidc.sh` runs a separate disposable provider experiment:
it bootstraps a synthetic user and public PKCE client, exchanges an authorization
code, verifies an ID-token signature and selected claims, and exercises negative
cases. Install `scripts/requirements-oidc-spike.txt` in a Python virtual
environment and set `OIDC_SPIKE_PYTHON` to its Python executable. It uses a
self-signed localhost-only demo and does not implement application login, BFF
sessions, logout, MFA, passkeys or enterprise federation.
