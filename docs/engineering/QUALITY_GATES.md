# CI/CD and test quality gates

Rust: cargo fmt, Clippy warnings policy, unit tests, integration tests with real PostgreSQL, migrations fresh/upgrade. Frontend: TS strict, ESLint/Prettier, Vitest, generated API client diff check, Playwright. Security: dependency and container scans, secret scan, auth/CSRF/IDOR/RLS cross-tenant tests, webhook signature and replay tests, API key scopes, negative permission/entitlement cases. API: OpenAPI lint and contract tests. Infrastructure: staging smoke test, image digest promotion, migration compatibility, rollback rehearsals, backup/restore drill.

## Performance
Measure p50/p95/p99 and throughput under representative load; no unvalidated numeric SLA or concurrency claim. Include tenant count and dataset size in benchmark reports.

## Required test matrices
Minimal Core vs all Extended vs representative optional subsets; Tenant A/B isolation; suspended/deleted tenant; expired/revoked session; duplicate/out-of-order payment events; concurrent last-owner transfer; job lease recovery; failed provisioning/deletion retry; unknown host/custom domain conflicts; overdue/grace/late payment; disabled feature/entitlement.
