#!/usr/bin/env bash
set -euo pipefail

# Discovery-only experiment: demo configuration and its self-signed certificate
# are not suitable for the application or a deployed environment.
image='ghcr.io/sebadob/rauthy:0.37.2@sha256:d733b7580f53c1601c286b5504853b2774e70245f5f9427d9bcda32496b753ee'
name="saas-rauthy-discovery-$(openssl rand -hex 6)"
metadata="$(mktemp)"
cleanup() { docker rm -f "$name" >/dev/null 2>&1 || true; rm -f "$metadata"; }
trap cleanup EXIT
docker run -d --rm --name "$name" -e LOCAL_TEST=true -p 127.0.0.1:8443:8443 "$image" >/dev/null
ready=false
for _ in {1..60}; do
  if curl --insecure --silent --fail --max-time 1 https://localhost:8443/auth/v1/.well-known/openid-configuration >"$metadata"; then ready=true; break; fi
  sleep 1
done
if [[ "$ready" != true ]]; then echo 'Rauthy discovery did not become available' >&2; exit 1; fi
python3 - "$metadata" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf8") as source:
    metadata = json.load(source)
assert metadata["issuer"] == "https://localhost:8443/auth/v1/"
assert "code" in metadata["response_types_supported"]
assert "S256" in metadata["code_challenge_methods_supported"]
print("Local Rauthy discovery advertises authorization code and S256 PKCE.")
PY
