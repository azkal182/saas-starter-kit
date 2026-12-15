#!/usr/bin/env bash
set -euo pipefail

# Every run owns a fresh Compose project and only removes its own test volume.
project="saas-db-check-$(openssl rand -hex 6)"
export APP_ENV=development
export SAAS_DEV_POSTGRES_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_MIGRATION_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_RUNTIME_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_POSTGRES_PORT=0
compose=(docker compose -p "$project" -f infra/compose/compose.yaml)
log_file="$(mktemp)"
api_pid=""
contract_python="${CONTRACT_PYTHON:-python3}"
cleanup() {
  if [[ -n "$api_pid" ]]; then kill "$api_pid" 2>/dev/null || true; wait "$api_pid" 2>/dev/null || true; fi
  "${compose[@]}" down -v --remove-orphans >/dev/null
  rm -f "$log_file"
}
trap cleanup EXIT

cargo build --workspace --bins --locked
"$contract_python" scripts/check_contract.py
"${compose[@]}" up -d --wait
db_port="$("${compose[@]}" port postgres 5432)"
db_port="${db_port##*:}"
export MIGRATION_DATABASE_URL="postgres://saas_migration:${SAAS_DEV_MIGRATION_PASSWORD}@127.0.0.1:${db_port}/saas_dev"
export DATABASE_URL="postgres://saas_runtime:${SAAS_DEV_RUNTIME_PASSWORD}@127.0.0.1:${db_port}/saas_dev"
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d postgres -v ON_ERROR_STOP=1 -c 'CREATE DATABASE saas_upgrade_test'
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d postgres -v ON_ERROR_STOP=1 -c 'GRANT CONNECT, CREATE ON DATABASE saas_upgrade_test TO saas_migration'
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_upgrade_test -v ON_ERROR_STOP=1 -c 'REVOKE CREATE ON SCHEMA public FROM PUBLIC; GRANT CREATE ON SCHEMA public TO saas_migration'
export MIGRATION_UPGRADE_DATABASE_URL="postgres://saas_migration:${SAAS_DEV_MIGRATION_PASSWORD}@127.0.0.1:${db_port}/saas_upgrade_test"
SAAS_DISPOSABLE_RLS_TEST=1 cargo test -p saas-api --locked --test migration_upgrade -- --ignored
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d postgres -v ON_ERROR_STOP=1 -c 'CREATE DATABASE saas_composition_test'
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d postgres -v ON_ERROR_STOP=1 -c 'GRANT CONNECT, CREATE ON DATABASE saas_composition_test TO saas_migration'
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_composition_test -v ON_ERROR_STOP=1 -c 'REVOKE CREATE ON SCHEMA public FROM PUBLIC; GRANT CREATE ON SCHEMA public TO saas_migration'
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_composition_test -v ON_ERROR_STOP=1 -c 'CREATE SCHEMA __saas_mig_intruder AUTHORIZATION saas_dev_admin'
export MIGRATION_COMPOSITION_DATABASE_URL="postgres://saas_migration:${SAAS_DEV_MIGRATION_PASSWORD}@127.0.0.1:${db_port}/saas_composition_test"
SAAS_DISPOSABLE_RLS_TEST=1 cargo test -p saas-api --locked --test module_migrations -- --ignored
target/debug/migrate
target/debug/migrate # Re-running must preserve an already migrated database.
target/debug/seed
target/debug/seed # Repeated seed must preserve existing records.
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_dev -v ON_ERROR_STOP=1 -c "UPDATE core.users SET display_name='Changed by developer' WHERE email='local-seed-a@example.invalid'" >/dev/null
if target/debug/seed >/dev/null 2>&1; then
  echo 'Seed unexpectedly accepted conflicting data' >&2
  exit 1
fi
preserved="$("${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_dev -At -v ON_ERROR_STOP=1 -c "SELECT display_name FROM core.users WHERE email='local-seed-a@example.invalid'")"
[[ "$preserved" == 'Changed by developer' ]]
"${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_dev -v ON_ERROR_STOP=1 -c "UPDATE core.users SET display_name='Local Seed User A' WHERE email='local-seed-a@example.invalid'" >/dev/null
if APP_ENV=production target/debug/seed >/dev/null 2>&1; then
  echo 'Seed unexpectedly accepted a non-development environment' >&2
  exit 1
fi
if MIGRATION_DATABASE_URL='postgres://saas_migration:synthetic@198.51.100.1/saas_dev' target/debug/seed >/dev/null 2>&1; then
  echo 'Seed unexpectedly accepted a non-loopback database' >&2
  exit 1
fi
if MIGRATION_DATABASE_URL='postgres://saas_migration:synthetic@127.0.0.1/other_database' target/debug/seed >/dev/null 2>&1; then
  echo 'Seed unexpectedly accepted a non-development database name' >&2
  exit 1
fi
seed_check="$("${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_dev -At -v ON_ERROR_STOP=1 -c "SELECT (SELECT count(*) FROM core.users WHERE email IN ('local-seed-a@example.invalid','local-seed-b@example.invalid')) = 2 AND (SELECT count(*) FROM core.tenants WHERE slug IN ('local-seed-a','local-seed-b') AND status='provisioning') = 2 AND (SELECT count(*) FROM core.membership_roles mr JOIN core.roles r ON (r.tenant_id,r.id)=(mr.tenant_id,mr.role_id) JOIN core.memberships m ON (m.tenant_id,m.id)=(mr.tenant_id,mr.membership_id) WHERE r.name='Owner' AND r.protected AND m.status='active') = 2")"
[[ "$seed_check" == t ]]
SAAS_DISPOSABLE_RLS_TEST=1 cargo test -p saas-api --locked --test core_seed -- --ignored
SAAS_DISPOSABLE_RLS_TEST=1 cargo test -p saas-api --locked --test core_rls -- --ignored
SAAS_DISPOSABLE_RLS_TEST=1 cargo test -p saas-api --locked --test auth_account -- --ignored
runtime_unscoped="$("${compose[@]}" exec -T -e PGPASSWORD="$SAAS_DEV_RUNTIME_PASSWORD" postgres psql -h 127.0.0.1 -U saas_runtime -d saas_dev -At -v ON_ERROR_STOP=1 -c "SELECT (SELECT count(*) FROM core.users) = 0 AND (SELECT count(*) FROM core.sessions) = 0")"
[[ "$runtime_unscoped" == t ]]
if "${compose[@]}" exec -T -e PGPASSWORD="$SAAS_DEV_RUNTIME_PASSWORD" postgres psql -h 127.0.0.1 -U saas_runtime -d saas_dev -v ON_ERROR_STOP=1 -c 'SELECT * FROM core.tenants' >/dev/null 2>&1; then
  echo 'Runtime role unexpectedly accessed Core tenant storage before tenant authorization exists' >&2
  exit 1
fi
SAAS_DISPOSABLE_RLS_TEST=1 cargo test -p saas-api --locked --test tenant_rls -- --ignored
if MIGRATION_DATABASE_URL="$DATABASE_URL" target/debug/migrate >/dev/null 2>&1; then
  echo 'Runtime role unexpectedly ran migrations' >&2
  exit 1
fi

role_check="$("${compose[@]}" exec -T -e PGPASSWORD="$SAAS_DEV_RUNTIME_PASSWORD" postgres \
  psql -h 127.0.0.1 -U saas_runtime -d saas_dev -At -v ON_ERROR_STOP=1 \
  -c "SELECT current_user = 'saas_runtime' AND NOT rolbypassrls AND NOT rolsuper AND NOT has_database_privilege(current_user, current_database(), 'CREATE') AND NOT has_schema_privilege(current_user, 'public', 'CREATE') AND NOT has_schema_privilege(current_user, 'foundation', 'CREATE') FROM pg_roles WHERE rolname = current_user")"
[[ "$role_check" == t ]]
if "${compose[@]}" exec -T -e PGPASSWORD="$SAAS_DEV_RUNTIME_PASSWORD" postgres \
  psql -h 127.0.0.1 -U saas_runtime -d saas_dev -v ON_ERROR_STOP=1 -c 'CREATE TABLE public.must_be_denied (id int)' >/dev/null 2>&1; then
  echo 'Runtime role unexpectedly created a table' >&2
  exit 1
fi
schema_owner="$("${compose[@]}" exec -T postgres psql -U saas_dev_admin -d saas_dev -At -c "SELECT pg_get_userbyid(nspowner) FROM pg_namespace WHERE nspname = 'foundation'")"
[[ "$schema_owner" == saas_migration ]]

API_PORT=0 target/debug/saas-api >"$log_file" 2>&1 &
api_pid=$!
for _ in {1..50}; do
  if grep -q 'API liveness listening on' "$log_file"; then break; fi
  kill -0 "$api_pid"
  sleep 0.1
done
api_address="$(sed -n 's/^API liveness listening on //p' "$log_file")"
[[ -n "$api_address" ]]
"$contract_python" scripts/check_contract.py --base-url "http://${api_address}" --path /health/live --status 200
"$contract_python" scripts/check_contract.py --base-url "http://${api_address}" --path /health/database --status 200
if [[ "${CHECK_CLIENT_LIVE:-0}" == 1 ]]; then
  node packages/api-client/test/live.mjs "http://${api_address}" available
fi
"$contract_python" scripts/check_contract.py --base-url "http://${api_address}" --path /api/v1/auth/callback --query 'code=synthetic-code' --status 400
"$contract_python" scripts/check_contract.py --base-url "http://${api_address}" --path /api/v1/auth/callback --query 'state=synthetic-state&code=synthetic-code' --status 503
"$contract_python" scripts/check_contract.py --base-url "http://${api_address}" --path /api/v1/account/profile --status 401
"$contract_python" scripts/check_contract.py --base-url "http://${api_address}" --path /api/v1/account/sessions --status 401
"${compose[@]}" stop postgres >/dev/null
"$contract_python" scripts/check_contract.py --base-url "http://${api_address}" --path /health/database --status 503
if [[ "${CHECK_CLIENT_LIVE:-0}" == 1 ]]; then
  node packages/api-client/test/live.mjs "http://${api_address}" unavailable
fi
echo 'Database migration, role isolation, and API database probe passed.'
