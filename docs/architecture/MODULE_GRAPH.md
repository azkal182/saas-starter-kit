# Module composition and dependency graph

Foundation: config, database, HTTP, telemetry, module registry, scheduling capability interfaces. Core includes mandatory durable lifecycle executor and outbox dispatcher; optional Background Jobs exposes general-purpose jobs.
Mandatory Core: identity adapter, tenant, membership/invitation, authz, sessions, audit, configuration.
Optional Extended: Billing, Entitlements, Usage Metering, Notifications, Storage, Webhooks, API Keys, Feature Flags, Background Jobs, Advanced SSO.

## Rules
- Modules register statically at compile time; manifest declares ID/version, required capabilities, routes, migrations, permissions, jobs, UI navigation and event contracts.
- Validate missing dependencies and cycles before serving requests; fail with actionable startup error.
- Background Jobs optional as installable implementation but required by any enabled module needing durable execution.
- Disabled module: no routes, workers, menus, migrations. Previously stored data remains intact until explicit audited removal.
- Modules must not require optional Billing to make basic tenant creation function; optional integrations use ports/adapters.
- Tenant provisioning/deletion invokes registered module lifecycle hooks with durable idempotent steps; failure recorded and retried/compensated.
- Test minimal Core composition, full Extended composition, and representative valid/invalid subsets.

## Example (illustrative, not fixed manifest syntax)
`billing -> core + entitlements + background_jobs`; `webhooks -> core + background_jobs`; `advanced_sso -> core + verified_rauthy_federation`; `storage -> core + s3_adapter`.

## Binding dependency matrix

| Module | Required optional dependencies |
|---|---|
| CORE | None |
| BILLING | ENTITLEMENTS,BACKGROUND_JOBS |
| ENTITLEMENTS | None |
| USAGE_METERING | BACKGROUND_JOBS |
| NOTIFICATIONS | BACKGROUND_JOBS |
| STORAGE | None |
| WEBHOOKS | BACKGROUND_JOBS |
| API_KEYS | None |
| FEATURE_FLAGS | None |
| BACKGROUND_JOBS | None |
| ADVANCED_SSO | None |

Advanced SSO additionally requires passed Rauthy spike; Storage requires S3 adapter. Optional integrations use capability ports; no cycles.
