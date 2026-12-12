# Proposed repository layout (implementation convention)

```text
/
  AGENTS.md
  docs/
  apps/
    api/                 # Rust Axum HTTP/BFF entry
    worker/              # Rust background runner
    web/                 # React/Vite portals
  crates/
    foundation/          # config, telemetry, DB abstractions
    core/                # tenant, identity, authz, audit
    modules/
      billing/
      entitlements/
      usage/
      notifications/
      storage/
      webhooks/
      api_keys/
      feature_flags/
      jobs/
      advanced_sso/
  packages/
    ui/
    api-client/          # OpenAPI generated; no manual drift
    auth/
    permissions/
    config/
  contracts/openapi/
  infra/compose/
  infra/caddy/
  .github/workflows/
  tests/e2e/
```

The exact crate/package naming is a reversible implementation convention. Keep ownership boundaries and dependency direction authoritative. Migrations belong to their modules and are registered only when installed. Avoid shared mutable domain god-modules.
