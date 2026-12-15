#!/usr/bin/env bash
set -euo pipefail

# Test users and credentials exist only in this temporary, localhost-only demo.
project="saas-oidc-spike-$(openssl rand -hex 6)"
workdir="$(mktemp -d)"
fixture="$workdir/bootstrap"
mkdir "$fixture"
chmod 755 "$workdir" "$fixture"
export SAAS_DEV_IDP_ADMIN_DB_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_IDP_DB_PASSWORD="$(openssl rand -hex 24)"
export SAAS_DEV_IDP_ADMIN_PASSWORD="Dev!A$(openssl rand -hex 24)"
export SAAS_DEV_IDP_ENCRYPTION_KEY="$(openssl rand -base64 32)"
cat >"$fixture/clients.json" <<'JSON'
[{"id":"slice0-spike","name":"Slice 0 spike","secret":null,"redirect_uris":["https://localhost:3000/auth/callback"],"enabled":true,"flows_enabled":["authorization_code","refresh_token"],"access_token_alg":"EdDSA","id_token_alg":"EdDSA","auth_code_lifetime":60,"access_token_lifetime":65,"scopes":["openid","profile","email"],"default_scopes":["openid","profile","email"],"challenges":["S256"],"force_mfa":false}]
JSON
cat >"$fixture/users.json" <<'JSON'
[{"email":"spike-user@example.com","given_name":"Spike","family_name":"User","password":{"Plain":"LocalSpike-Testing-123!"},"roles":["user"],"enabled":true,"email_verified":true}]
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
compose=(docker compose -p "$project" -f infra/compose/identity.yaml -f "$workdir/override.yaml")
cleanup() { "${compose[@]}" down -v --remove-orphans >/dev/null 2>&1 || true; rm -rf "$workdir"; }
trap cleanup EXIT
"${compose[@]}" up -d
ready=false
for _ in {1..75}; do
  if curl --insecure --silent --fail --max-time 1 https://localhost:8443/auth/v1/.well-known/openid-configuration >/dev/null; then ready=true; break; fi
  sleep 1
done
if [[ "$ready" != true ]]; then echo 'Local Rauthy discovery did not become available' >&2; exit 1; fi
"${OIDC_SPIKE_PYTHON:-python3}" scripts/spike_rauthy_oidc.py
