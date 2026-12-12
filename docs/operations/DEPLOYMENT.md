# Deployment and release operations

Single VPS, separate Docker Compose projects for staging and production, separate networks, DB/IdP logical databases, secrets, buckets and Midtrans environments. Caddy handles TLS and verified custom domains; one frontend image initially for five logical portals. Rust API/BFF and worker separate processes. Resource limits particularly for staging; health/readiness probes; nonroot minimal images.

GitHub Actions hosted runners build/test/scan, publish immutable GHCR digest. Staging deploy automatic; production requires manual approval and promotes **same digest**. Restricted SSH deploy identity. Migrations run one-off after preflight and before traffic cutover as appropriate; use expand-contract changes. Rollback application digest only if schema remains compatible; destructive DB rollback is not assumed. Secret rotation and provider key isolation required.

## Release checklist
Contract tests, fresh/upgrade migrations, RLS, E2E, scans, staging smoke, backup freshness, operational alerts, production approval, postdeploy smoke, rollback plan. Never expose raw container management via SaaS Admin.
