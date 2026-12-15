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

## Naming convention (technical & domain, never slice-based)
- **Strict rule:** Name every file, folder, module, OpenAPI spec, migration, test suite, function, type, and variable after its **technical responsibility or domain concept**, never after a slice number or delivery phase.
  - **Allowed:** `apps/api/src/auth/oidc.rs`, `contracts/openapi/core.yaml` (or `openapi.yaml`), `apps/web/e2e/auth-login.spec.ts`, `begin_tenant_transaction()`, `operationalStatus`.
  - **Forbidden:** `slice1.rs`, `contracts/openapi/slice-1.yaml`, `e2e/slice1-smoke.spec.ts`, `runSlice1Migration()`, `slice1Flag`.
- Slice numbers belong only in roadmap/progress documents (`docs/engineering/IMPLEMENTATION_ROADMAP.md`, `docs/engineering/PROGRESS.md`) and temporary fixture UI notices (`targetSlice`).
