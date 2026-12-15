# AGENTS.md — Binding instructions for AI coding agents

## Primary rule: build vertical slices, never backend-first waterfall
For every user-visible feature, implement the smallest usable end-to-end slice: schema/RLS/migration → OpenAPI review → backend endpoint/application service → generated TS client → React UI → integrated tests → Playwright journey. **Backend and frontend work in parallel in the same slice.** Start UI layout, forms, loading/error/empty states and API data needs as soon as the contract is drafted; do not wait for all backend modules to finish. If frontend reveals a data-contract mismatch, revise the reviewed OpenAPI and backend within the same slice. Do not mark a slice complete if the frontend only uses hardcoded mock data.

## Workflow
1. Read README and all relevant product/architecture/module contracts.
2. Identify user journey, actor, tenant context, permissions, entitlement, API shape, data ownership and failure states.
3. Write acceptance criteria and proposed OpenAPI diff; review contract before coding.
4. Implement migration/RLS and service; simultaneously implement React route, form/table, typed generated client, and states.
5. Add tests: positive, forbidden, cross-tenant, concurrency/idempotency where applicable, UI and E2E.
6. Run quality gates; report actual evidence, unresolved technical spikes and changes.

## Non-negotiable
- No all-backend-first phases; no frontend-only mock presented as production complete.
- No bypassing RLS, authz, entitlements, CSRF, or tenant host verification.
- No direct cross-module table mutation; use module public interfaces/events.
- No storing access/refresh tokens in browser localStorage; BFF owns server-side tokens.
- No mandatory MFA or Passkeys: opt-in for all, including admins.
- No automatic email-only external identity linking.
- No uncontrolled destructive migration or data purge when disabling optional modules.
- No fabricated verification results, benchmark numbers, legal retention requirements, vendor support or user decisions.
- Treat external provider compatibility as unverified until an executable technical spike passes.
- Prefer incremental, reviewable PRs with backend + frontend + tests per feature.
- **Technical/domain naming only (never slice-based naming):** All technical artifacts — file names, folder names, module/crate/package names, OpenAPI contract files, database migrations, test files, functions, types, and variables — MUST be named after their technical responsibility or domain concept (e.g., `auth_callback.rs`, `core.yaml`, `auth-login.spec.ts`, `createSession`, `tenantId`), NEVER after a slice number or delivery phase (never `slice1.rs`, `slice-1.yaml`, `slice1-login.spec.ts`, `handleSlice1Auth`, `slice0Status`). Keep slice numbers strictly in planning/progress documentation (`IMPLEMENTATION_ROADMAP.md`, `PROGRESS.md`) and temporary fixture notices (`targetSlice`). Existing Slice 0 filenames remain until refactored, and all new or renamed artifacts from Slice 1 onward must follow this rule strictly.

## Definition of complete
Feature journey demonstrably works against real local API and DB, generated client matches reviewed OpenAPI, relevant security and failure tests pass, migrations tested, and docs/observability updated. Compilation alone is insufficient.

## Progress tracking
When implementation or verification status changes, reconcile the affected slices with current evidence and update `docs/engineering/PROGRESS.md` in the same change. Record actual results, unrun or stale checks, blockers and next steps; never infer completion from file presence or compilation. Preserve unrelated entries and do not mark a slice complete without its applicable gates. A read-only progress inquiry does not itself require modifying the file.

## Escalation
If contract conflicts with approved business rule or requires a new irreversible product choice, stop affected work, describe options and recommended ADR. Continue independent slices when safe.

## Revision 1.1 mandatory inputs
Read independent module specification, operation catalog, data dictionary, page inventory and matching acceptance IDs before each slice. Follow delegated defaults in docs/decisions/REVISION_DECISIONS.md; do not reopen settled decisions. Implement frontend as soon as a user-facing operation can be designed; no backend-first waterfall. Core lifecycle executor is mandatory, optional Background Jobs separate. Do not claim executable OpenAPI or migrations already exist; author and review them in the slice.
