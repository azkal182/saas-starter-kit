# Usage Metering — independent specification

## Scope and dependencies
Idempotent usage ingestion and aggregates. Depends on Core (except Core itself) and BACKGROUND_JOBS.

## Entities and persistence
- `metrics`: id, key, unit, aggregation
- `usage_events`: id, tenant_id, metric_id, source_event_id, quantity, occurred_at, ingested_at; unique tenant+metric+source_event_id
- `usage_aggregates`: id, tenant_id, metric_id, window_start, window_end, quantity

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| POST | /platform/usage/metrics | platform.usage.manage | Platform | key,unit,aggregation | Metric | Admin / Metrics | Default sum, nonnegative integer quantities |
| POST | T/usage/events | usage.ingest | Service | metric_key,source_event_id,quantity,occurred_at | UsageEvent | None / Internal producer | Idempotent; mismatched duplicate conflict |
| GET | T/usage | usage.read | Owner,Admin | - | UsageAggregate[] | Console / Usage | UTC window filters |
| POST | /platform/usage/recompute | platform.usage.manage | Platform | tenant_id,metric_key,window_start,window_end | Operation | Admin / Usage repair | Audited rebuild |

## Business rules and state transitions
Use UTC daily/monthly windows, late events recompute affected window. Reject future events beyond 5 minutes. No automatic overage billing. Raw usage retained 365 days default; aggregate retention configurable. Quota enforcement uses atomic authoritative counters, not delayed reports.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **USAGE_METERING-01:** Given the permitted actor and valid state, `POST /platform/usage/metrics` satisfies: Default sum, nonnegative integer quantities. Verify response, persisted invariant and corresponding Admin / Metrics state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **USAGE_METERING-02:** Given the permitted actor and valid state, `POST T/usage/events` satisfies: Idempotent; mismatched duplicate conflict. Verify response, persisted invariant and corresponding None / Internal producer state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **USAGE_METERING-03:** Given the permitted actor and valid state, `GET T/usage` satisfies: UTC window filters. Verify response, persisted invariant and corresponding Console / Usage state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **USAGE_METERING-04:** Given the permitted actor and valid state, `POST /platform/usage/recompute` satisfies: Audited rebuild. Verify response, persisted invariant and corresponding Admin / Usage repair state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
