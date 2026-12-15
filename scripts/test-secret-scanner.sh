#!/usr/bin/env bash
set -euo pipefail

image='ghcr.io/gitleaks/gitleaks:v8.30.1@sha256:b109bc5f8f76a38196a3e413704fc5b9e3c32360bce4e4b603bd6f45b3721dbb'
test_dir="$(mktemp -d)"
trap 'rm -rf "$test_dir"' EXIT
mkdir -p "$test_dir/docs/contracts"
cp .gitleaks.toml "$test_dir/.gitleaks.toml"
# Synthetic, random test value; deliberately never printed.
printf 'token = "ghp_%s"\n' "$(openssl rand -hex 18)" > "$test_dir/docs/contracts/API_CONTRACT.md"
status=0
docker run --rm --network none --read-only --user "$(id -u):$(id -g)" --cap-drop ALL --security-opt no-new-privileges \
  -v "$test_dir:/scan:ro" "$image" dir /scan --config /scan/.gitleaks.toml --redact --no-banner --exit-code 42 >/dev/null 2>&1 || status=$?
if [[ "$status" != 42 ]]; then
  echo "Secret scanner did not reject the synthetic credential (exit $status)" >&2
  exit 1
fi
echo 'Secret scanner rejects a synthetic credential, including in an allowlisted documentation path.'
