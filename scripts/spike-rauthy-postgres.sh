#!/usr/bin/env bash
set -euo pipefail

# Demo-only experiment. Does not exercise login, token validation, or sessions.
image='ghcr.io/sebadob/rauthy:0.37.2@sha256:d733b7580f53c1601c286b5504853b2774e70245f5f9427d9bcda32496b753ee'
run_id="$(openssl rand -hex 6)"
network="saas-rauthy-pg-$run_id"
db="saas-rauthy-db-$run_id"
idp="saas-rauthy-idp-$run_id"
password="$(openssl rand -hex 24)"
metadata="$(mktemp)"
cleanup() {
  docker rm -f "$idp" "$db" >/dev/null 2>&1 || true
  docker network rm "$network" >/dev/null 2>&1 || true
  rm -f "$metadata"
}
trap cleanup EXIT
docker network create "$network" >/dev/null
docker run -d --rm --name "$db" --network "$network" --network-alias pg \
  -e POSTGRES_USER=rauthy -e POSTGRES_DB=rauthy -e POSTGRES_PASSWORD="$password" \
  postgres:17-alpine >/dev/null
db_ready=false
for _ in {1..45}; do
  if docker exec "$db" pg_isready -h 127.0.0.1 -U rauthy -d rauthy >/dev/null 2>&1; then db_ready=true; break; fi
  sleep 1
done
[[ "$db_ready" == true ]]
docker run -d --rm --name "$idp" --network "$network" -p 127.0.0.1:8443:8443 \
  -e LOCAL_TEST=true -e HIQLITE=false -e PG_HOST=pg -e PG_USER=rauthy \
  -e PG_DB_NAME=rauthy -e PG_PASSWORD="$password" -e PG_TLS=disable "$image" >/dev/null
idp_ready=false
for _ in {1..60}; do
  if curl --insecure --silent --fail --max-time 1 https://localhost:8443/auth/v1/.well-known/openid-configuration >"$metadata"; then idp_ready=true; break; fi
  sleep 1
done
[[ "$idp_ready" == true ]]
python3 - "$metadata" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf8") as source:
    metadata = json.load(source)
assert metadata["issuer"] == "https://localhost:8443/auth/v1/"
assert "code" in metadata["response_types_supported"]
assert "S256" in metadata["code_challenge_methods_supported"]
PY
table_count="$(docker exec "$db" psql -U rauthy -d rauthy -At -c "SELECT count(*) FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE'")"
[[ "$table_count" -gt 0 ]]
echo "Local demo OIDC discovery is available; PostgreSQL contains $table_count Rauthy tables."
