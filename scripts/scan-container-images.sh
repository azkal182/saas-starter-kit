#!/usr/bin/env bash
set -euo pipefail

# Scan the actual Compose images without granting the scanner the Docker socket
# or mounting the repository. The database is downloaded before offline scans.
scanner='ghcr.io/aquasecurity/trivy:0.77.0@sha256:6c905f47039ccead7e05e9c452b9a880e02d5a410d7eb6b70fa71fd9f7f54a36'
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
mkdir "$workdir/cache"
mapfile -t images < <(docker compose --env-file .env.example -f infra/compose/compose.yaml -f infra/compose/identity.yaml config --images | sort -u)
if [[ ${#images[@]} -eq 0 ]]; then
  echo 'No Compose images found; refusing an empty scan.' >&2
  exit 1
fi
docker pull "$scanner" >/dev/null
docker run --rm --user "$(id -u):$(id -g)" -v "$workdir/cache:/cache" "$scanner" image --cache-dir /cache --download-db-only --no-progress
result=0
for image in "${images[@]}"; do
  echo "Scanning Compose image: $image"
  if ! docker image inspect "$image" >/dev/null 2>&1; then
    docker pull "$image" >/dev/null
  fi
  docker image save -o "$workdir/image.tar" "$image"
  if ! docker run --rm --network none --user "$(id -u):$(id -g)" -v "$workdir/cache:/cache" -v "$workdir/image.tar:/image.tar:ro" "$scanner" image --cache-dir /cache --skip-db-update --no-progress --input /image.tar --scanners vuln --severity HIGH,CRITICAL --exit-code 1; then
    result=1
  fi
  rm -f "$workdir/image.tar"
done
exit "$result"
