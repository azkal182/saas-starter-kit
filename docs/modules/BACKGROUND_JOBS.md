# Background Jobs — independent specification

## Scope and dependencies
Optional general-purpose durable jobs. Depends on Core (except Core itself).

## Entities and persistence
- `jobs`: id, tenant_id?, kind, payload_json, status, attempts, max_attempts, run_at, lease_until?, lease_token?, last_error?, dedupe_key?

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | /platform/jobs | platform.jobs.manage | Platform | - | Job[] | Admin / Jobs | Redacted payload |
| POST | /platform/jobs/{id}/replay | platform.jobs.manage | Platform | - | Job | Admin / Dead letters | New linked job; safe handler only |
| POST | /platform/jobs/{id}/cancel | platform.jobs.manage | Platform | - | Job | Admin / Jobs | Queued/retry only |
| GET | T/jobs | jobs.read | Owner,Admin | - | Job[] | Console / Operations | Tenant-owned visible jobs only |

## Business rules and state transitions
Internal enqueue API only, registered typed handlers. PostgreSQL SKIP LOCKED claim, lease 60s, heartbeat 20s, fencing token on completion; expired lease reclaim. Default five total attempts, backoff+jitter; module-specific overrides. No arbitrary code execution. Core lifecycle executor remains mandatory and independent. Job cancellation cannot undo completed effects.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **BACKGROUND_JOBS-01:** Given the permitted actor and valid state, `GET /platform/jobs` satisfies: Redacted payload. Verify response, persisted invariant and corresponding Admin / Jobs state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BACKGROUND_JOBS-02:** Given the permitted actor and valid state, `POST /platform/jobs/{id}/replay` satisfies: New linked job; safe handler only. Verify response, persisted invariant and corresponding Admin / Dead letters state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BACKGROUND_JOBS-03:** Given the permitted actor and valid state, `POST /platform/jobs/{id}/cancel` satisfies: Queued/retry only. Verify response, persisted invariant and corresponding Admin / Jobs state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BACKGROUND_JOBS-04:** Given the permitted actor and valid state, `GET T/jobs` satisfies: Tenant-owned visible jobs only. Verify response, persisted invariant and corresponding Console / Operations state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
