#!/usr/bin/env bash
set -euo pipefail

# Runs Slice 0 frontend Playwright smoke tests against a real local Rust API
# and a disposable PostgreSQL container (removed on exit).
project="saas-web-smoke-$(openssl rand -hex 6)"
export APP_ENV=development
export SAAS_DEV_POSTGRES_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_MIGRATION_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_RUNTIME_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_POSTGRES_PORT=0
compose=(docker compose -p "$project" -f infra/compose/compose.yaml)
api_log="$(mktemp)"
web_log="$(mktemp)"
api_pid=""
web_pid=""

cleanup() {
  if [[ -n "$web_pid" ]]; then kill "$web_pid" 2>/dev/null || true; wait "$web_pid" 2>/dev/null || true; fi
  if [[ -n "$api_pid" ]]; then kill "$api_pid" 2>/dev/null || true; wait "$api_pid" 2>/dev/null || true; fi
  "${compose[@]}" down -v --remove-orphans >/dev/null 2>&1 || true
  rm -f "$api_log" "$web_log"
}
trap cleanup EXIT

pnpm api:check
pnpm web:build
cargo build --workspace --bins --locked

"${compose[@]}" up -d --wait
db_port="$("${compose[@]}" port postgres 5432)"
db_port="${db_port##*:}"
export MIGRATION_DATABASE_URL="postgres://saas_migration:${SAAS_DEV_MIGRATION_PASSWORD}@127.0.0.1:${db_port}/saas_dev"
export DATABASE_URL="postgres://saas_runtime:${SAAS_DEV_RUNTIME_PASSWORD}@127.0.0.1:${db_port}/saas_dev"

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

# Pick an ephemeral port for Vite preview on loopback.
web_port="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')"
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

run_playwright() {
  local spec="$1"
  if [[ "${PLAYWRIGHT_USE_DOCKER:-0}" != "1" ]] && ldconfig -p 2>/dev/null | grep -q 'libnspr4.so'; then
    PLAYWRIGHT_BASE_URL="http://127.0.0.1:${web_port}" \
      pnpm --filter @saas/web exec playwright test "$spec"
    return
  fi

  local docker_os
  docker_os="$(docker info --format '{{.OperatingSystem}}' 2>/dev/null || true)"
  local pw_host="127.0.0.1"
  local net_args=(--network=host)
  if [[ "$docker_os" == *"Docker Desktop"* ]]; then
    pw_host="host.docker.internal"
    net_args=(--add-host=host.docker.internal:host-gateway)
  fi

  docker run --rm --ipc=host "${net_args[@]}" \
    -v "${PWD}/apps/web:/work/apps/web:ro" \
    -v "${PWD}/node_modules:/work/node_modules:ro" \
    -w /work/apps/web \
    -e "PLAYWRIGHT_BASE_URL=http://${pw_host}:${web_port}" \
    mcr.microsoft.com/playwright:v1.66.0-noble \
    ./node_modules/.bin/playwright test "$spec" --output=/tmp/pw-results
}

run_playwright e2e/slice0-smoke.spec.ts
run_playwright e2e/auth-account.spec.ts

"${compose[@]}" stop postgres >/dev/null

run_playwright e2e/slice0-db-unavailable.spec.ts

echo 'Slice 0 frontend Playwright smoke tests passed against real local API and PostgreSQL.'
