#!/usr/bin/env bash
set -euo pipefail

# Scan a temporary snapshot of tracked and non-ignored files; do not scan local
# .env files, build artifacts or the Git database. Findings are always redacted.
image='ghcr.io/gitleaks/gitleaks:v8.30.1@sha256:b109bc5f8f76a38196a3e413704fc5b9e3c32360bce4e4b603bd6f45b3721dbb'
scan_dir="$(mktemp -d)"
trap 'rm -rf "$scan_dir"' EXIT
git ls-files -z --cached --others --exclude-standard | tar --null -T - -cf - | tar -xf - -C "$scan_dir"
docker run --rm --network none --read-only --user "$(id -u):$(id -g)" --cap-drop ALL --security-opt no-new-privileges \
  -v "$scan_dir:/scan:ro" "$image" dir /scan --config /scan/.gitleaks.toml --redact --no-banner --no-color
