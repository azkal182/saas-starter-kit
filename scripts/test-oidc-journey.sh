#!/usr/bin/env bash
set -euo pipefail

# Runs the end-to-end Slice 1 OIDC login, Account Profile, and Session Revocation
# Playwright journey against real disposable PostgreSQL + Rauthy + saas-api.
project_db="saas-oidc-db-$(openssl rand -hex 6)"
project_idp="saas-oidc-idp-$(openssl rand -hex 6)"
workdir="$(mktemp -d)"
fixture="$workdir/bootstrap"
mkdir -p "$fixture"
chmod 755 "$workdir" "$fixture"

export APP_ENV=development
export SAAS_DEV_POSTGRES_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_MIGRATION_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_RUNTIME_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_POSTGRES_PORT=0
export SAAS_DEV_IDP_ADMIN_DB_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_IDP_DB_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_IDP_ADMIN_PASSWORD="Dev!A$(openssl rand -hex 24)"
export SAAS_DEV_IDP_ENCRYPTION_KEY="$(openssl rand -base64 32)"

compose_db=(docker compose -p "$project_db" -f infra/compose/compose.yaml)
compose_idp=(docker compose -p "$project_idp" -f infra/compose/identity.yaml -f "$workdir/override.yaml")
api_log="$workdir/api.log"
web_log="$workdir/web.log"
api_pid=""
web_pid=""

cleanup() {
  if [[ -n "$web_pid" ]]; then kill "$web_pid" 2>/dev/null || true; wait "$web_pid" 2>/dev/null || true; fi
  if [[ -n "$api_pid" ]]; then kill "$api_pid" 2>/dev/null || true; wait "$api_pid" 2>/dev/null || true; fi
  "${compose_idp[@]}" down -v --remove-orphans >/dev/null 2>&1 || true
  "${compose_db[@]}" down -v --remove-orphans >/dev/null 2>&1 || true
  rm -rf "$workdir"
}
trap cleanup EXIT

web_port="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')"

cat >"$fixture/clients.json" <<JSON
[{"id":"saas-web","name":"SaaS Starter Kit Web","secret":null,"redirect_uris":["http://localhost:${web_port}/api/v1/auth/callback"],"enabled":true,"flows_enabled":["authorization_code","refresh_token"],"access_token_alg":"EdDSA","id_token_alg":"EdDSA","auth_code_lifetime":60,"access_token_lifetime":300,"scopes":["openid","profile","email"],"default_scopes":["openid","profile","email"],"challenges":["S256"],"force_mfa":false}]
JSON

cat >"$fixture/users.json" <<'JSON'
[{"email":"oidc-e2e@example.com","given_name":"OIDC","family_name":"Tester","password":{"Plain":"LocalOidc-Testing-123!"},"roles":["user"],"enabled":true,"email_verified":true}]
JSON

cat >"$workdir/override.yaml" <<YAML
services:
  identity:
    environment:
      BOOTSTRAP_DIR: /app/bootstrap
      TOKEN_REVOKE_ON_LOGOUT: "true"
    volumes:
      - $fixture:/app/bootstrap:ro
YAML

pnpm api:check
pnpm web:build
cargo build --workspace --bins --locked

"${compose_db[@]}" up -d --wait
"${compose_idp[@]}" up -d

ready=false
for _ in {1..75}; do
  if curl --insecure --silent --fail --max-time 1 https://localhost:8443/auth/v1/.well-known/openid-configuration >/dev/null; then
    ready=true
    break
  fi
  sleep 1
done
if [[ "$ready" != true ]]; then
  echo "Local Rauthy discovery did not become available" >&2
  exit 1
fi

db_port="$("${compose_db[@]}" port postgres 5432)"
db_port="${db_port##*:}"
export MIGRATION_DATABASE_URL="postgres://saas_migration:${SAAS_DEV_MIGRATION_PASSWORD}@127.0.0.1:${db_port}/saas_dev"
export DATABASE_URL="postgres://saas_runtime:${SAAS_DEV_RUNTIME_PASSWORD}@127.0.0.1:${db_port}/saas_dev"
export SESSION_ENCRYPTION_KEY="$(openssl rand -base64 32)"
export OIDC_ISSUER="https://localhost:8443/auth/v1/"
export OIDC_CLIENT_ID="saas-web"
export OIDC_REDIRECT_URI="http://localhost:${web_port}/api/v1/auth/callback"
export OIDC_ALLOW_INSECURE_LOCALHOST_TLS="true"

target/debug/migrate
target/debug/seed

API_PORT=0 target/debug/saas-api >"$api_log" 2>&1 &
api_pid=$!
for _ in {1..50}; do
  if grep -q 'API liveness listening on' "$api_log"; then break; fi
  kill -0 "$api_pid"
  sleep 0.1
done
api_address="$(sed -n 's/^API liveness listening on //p' "$api_log")"
[[ -n "$api_address" ]]

VITE_API_PROXY_TARGET="http://${api_address}" \
  pnpm --filter @saas/web exec vite preview --host 127.0.0.1 --port "$web_port" --strictPort >"$web_log" 2>&1 &
web_pid=$!

web_ready=0
for _ in {1..50}; do
  if curl -fsS "http://127.0.0.1:${web_port}/" >/dev/null 2>&1; then
    web_ready=1
    break
  fi
  kill -0 "$web_pid"
  sleep 0.1
done
if [[ "$web_ready" != "1" ]]; then
  echo "Vite preview failed to become ready:" >&2
  cat "$web_log" >&2
  exit 1
fi

if [[ "${PLAYWRIGHT_USE_DOCKER:-0}" != "1" ]] && ldconfig -p 2>/dev/null | grep -q 'libnspr4.so'; then
  PLAYWRIGHT_BASE_URL="http://localhost:${web_port}" \
    pnpm --filter @saas/web exec playwright test e2e/auth-oidc-journey.spec.ts
else
  docker_os="$(docker info --format '{{.OperatingSystem}}' 2>/dev/null || true)"
  net_args=(--network=host)
  resolver_env=()
  if [[ "$docker_os" == *"Docker Desktop"* ]]; then
    net_args=(--add-host=host.docker.internal:host-gateway)
    resolver_env=(-e "PLAYWRIGHT_HOST_RESOLVER_RULES=MAP localhost host.docker.internal")
  fi

  docker run --rm --ipc=host "${net_args[@]}" \
    -v "${PWD}/apps/web:/work/apps/web:ro" \
    -v "${PWD}/node_modules:/work/node_modules:ro" \
    -w /work/apps/web \
    -e "PLAYWRIGHT_BASE_URL=http://localhost:${web_port}" \
    -e "PLAYWRIGHT_IGNORE_HTTPS_ERRORS=1" \
    "${resolver_env[@]}" \
    mcr.microsoft.com/playwright:v1.66.0-noble \
    ./node_modules/.bin/playwright test e2e/auth-oidc-journey.spec.ts --output=/tmp/pw-results
fi

echo "Interactive Rauthy OIDC E2E journey passed against real Rauthy, saas-api, and PostgreSQL."
