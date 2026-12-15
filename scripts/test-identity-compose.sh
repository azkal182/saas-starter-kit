#!/usr/bin/env bash
set -euo pipefail

# Uses only a new disposable Compose project, then removes its test volume.
project="saas-idp-test-$(openssl rand -hex 6)"
export SAAS_DEV_IDP_ADMIN_DB_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_IDP_DB_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_IDP_ADMIN_PASSWORD="Dev!A$(openssl rand -hex 24)"
export SAAS_DEV_IDP_ENCRYPTION_KEY="$(openssl rand -base64 32)"
compose=(docker compose -p "$project" -f infra/compose/identity.yaml)
workdir="$(mktemp -d)"
cleanup() { "${compose[@]}" down -v --remove-orphans >/dev/null; rm -rf "$workdir"; }
trap cleanup EXIT

wait_for_discovery() {
  for _ in {1..75}; do
    if curl --insecure --silent --fail --max-time 1 https://localhost:8443/auth/v1/.well-known/openid-configuration >"$workdir/discovery.json"; then return 0; fi
    sleep 1
  done
  echo 'Rauthy discovery did not become available' >&2
  return 1
}
jwks_fingerprint() {
  # The demo issuer and JWKS endpoint must remain on the local HTTPS listener.
  local jwks_url
  jwks_url="$(python3 - "$workdir/discovery.json" <<'PY'
import json, sys
from urllib.parse import urlsplit
with open(sys.argv[1], encoding="utf8") as source:
    data = json.load(source)
assert data["issuer"] == "https://localhost:8443/auth/v1/"
url = data["jwks_uri"]
parts = urlsplit(url)
assert parts.scheme == "https" and parts.hostname == "localhost" and parts.port == 8443
print(url)
PY
)"
  curl --insecure --silent --show-error --fail "$jwks_url" | python3 -c 'import json, sys; keys=json.load(sys.stdin)["keys"]; assert keys; print(" ".join(sorted(key["kid"] for key in keys)))'
}

"${compose[@]}" up -d
wait_for_discovery
before="$(jwks_fingerprint)"
role="$("${compose[@]}" exec -T identity-db psql -U saas_idp_admin -d rauthy -At -v ON_ERROR_STOP=1 -c "SELECT NOT rolsuper AND NOT rolbypassrls AND NOT rolcreatedb AND NOT rolcreaterole FROM pg_roles WHERE rolname = 'rauthy'")"
[[ "$role" == t ]]
table_count="$("${compose[@]}" exec -T identity-db psql -U saas_idp_admin -d rauthy -At -c "SELECT count(*) FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE'")"
[[ "$table_count" -gt 0 ]]
"${compose[@]}" up -d --no-deps --force-recreate identity
wait_for_discovery
after="$(jwks_fingerprint)"
[[ "$before" == "$after" ]]
echo 'Rauthy demo started against isolated PostgreSQL and retained public signing key IDs after recreation.'
