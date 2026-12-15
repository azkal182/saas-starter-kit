#!/usr/bin/env bash
set -euo pipefail

# A separate Compose project and credentials prevent touching development data.
project="saas-dev-smoke-$(openssl rand -hex 6)"
workdir="$(mktemp -d)"
env_file="$workdir/.env"
log_file="$workdir/api.log"
api_pid=""
stack_mode="${SAAS_TEST_STACK:-backend}"
export COMPOSE_PROJECT_NAME="$project"
export SAAS_DEV_ENV_FILE="$env_file"
export API_PORT=0
cleanup() {
  if [[ -n "$api_pid" ]]; then kill -- "-$api_pid" 2>/dev/null || true; wait "$api_pid" 2>/dev/null || true; fi
  docker compose --env-file "$env_file" -f infra/compose/identity.yaml down -v --remove-orphans >/dev/null 2>&1 || true
  docker compose --env-file "$env_file" -f infra/compose/compose.yaml down -v --remove-orphans >/dev/null 2>&1 || true
  rm -rf "$workdir"
}
trap cleanup EXIT
umask 077
if [[ "${SAAS_TEST_ENV_MODE:-new}" == example ]]; then
  cp .env.example "$env_file"
  python3 scripts/init_local_env.py --path "$env_file" --fill-placeholders >/dev/null
else
  python3 scripts/init_local_env.py --path "$env_file" >/dev/null
fi
# Exercise URL-encoded credentials without introducing duplicate keys.
SAAS_SMOKE_ENV_FILE="$env_file" python3 - <<'PY'
import os, secrets
from pathlib import Path
p = Path(os.environ['SAAS_SMOKE_ENV_FILE'])
values = {'SAAS_DEV_MIGRATION_PASSWORD': 'Dev@' + secrets.token_hex(24),
          'SAAS_DEV_RUNTIME_PASSWORD': 'Dev%' + secrets.token_hex(24),
          'SAAS_DEV_POSTGRES_PORT': '0'}
lines = p.read_text().splitlines()
p.write_text('\n'.join(f'{name}={values[name]}' if sep and name in values else line
    for line in lines for name, sep, _ in [line.partition('=')]) + '\n')
PY

if [[ "$stack_mode" == full ]]; then
  export WEB_PORT="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')"
  setsid make dev >"$log_file" 2>&1 &
else
  setsid python3 scripts/dev_backend.py >"$log_file" 2>&1 &
fi
api_pid=$!
for _ in {1..120}; do
  if grep -q 'API liveness listening on' "$log_file"; then break; fi
  if ! kill -0 "$api_pid" 2>/dev/null; then
    # Avoid exposing the process environment or any provider bootstrap secrets.
    echo 'Backend exited before becoming available; inspect the development setup.' >&2
    exit 1
  fi
  sleep 1
done
address="$(sed -n 's/^API liveness listening on //p' "$log_file")"
[[ -n "$address" ]]
[[ "$(curl --silent --show-error --fail "http://${address}/health/live")" == '{"status":"alive"}' ]]
[[ "$(curl --silent --show-error --fail "http://${address}/health/database")" == '{"status":"available"}' ]]
if [[ "$stack_mode" == full ]]; then
  web_ready=0
  for _ in {1..60}; do
    if curl --silent --show-error --fail "http://127.0.0.1:${WEB_PORT}/" >"$workdir/web.html" 2>/dev/null; then
      web_ready=1
      break
    fi
    if ! kill -0 "$api_pid" 2>/dev/null; then
      echo 'Integrated stack exited before the frontend became available.' >&2
      exit 1
    fi
    sleep 1
  done
  [[ "$web_ready" == 1 ]]
  grep -q 'src="/src/main.tsx"' "$workdir/web.html"
  [[ "$(curl --silent --show-error --fail "http://127.0.0.1:${WEB_PORT}/health/live")" == '{"status":"alive"}' ]]
  [[ "$(curl --silent --show-error --fail "http://127.0.0.1:${WEB_PORT}/health/database")" == '{"status":"available"}' ]]
  [[ "$(curl --silent --output /dev/null --write-out '%{http_code}' "http://127.0.0.1:${WEB_PORT}/api/v1/auth/callback")" == 400 ]]
fi
make seed
make seed
kill -- "-$api_pid"
wait "$api_pid" 2>/dev/null || true
api_pid=""
if [[ "$stack_mode" == full ]]; then
  for _ in {1..30}; do
    if ! curl --silent --fail "http://127.0.0.1:${WEB_PORT}/" >/dev/null 2>&1 && ! curl --silent --fail "http://${address}/health/live" >/dev/null 2>&1; then break; fi
    sleep 1
  done
  ! curl --silent --fail "http://127.0.0.1:${WEB_PORT}/" >/dev/null 2>&1
  ! curl --silent --fail "http://${address}/health/live" >/dev/null 2>&1
fi
make dev-down
docker volume inspect "${project}_saas_postgres_data" "${project}_identity_postgres_data" >/dev/null
echo "Development startup ($stack_mode), migration, PostgreSQL and identity discovery passed."
