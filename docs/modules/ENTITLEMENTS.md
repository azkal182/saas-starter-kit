# Entitlements — independent specification

## Scope and dependencies
Feature grants and quotas. Depends on Core (except Core itself).

## Entities and persistence
- `features`: id, key, name, kind, unit?
- `plan_grants`: id, plan_version_id, feature_id, enabled, quota?
- `tenant_grants`: id, tenant_id, feature_id, enabled, quota?, expires_at?, reason

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | /platform/entitlements/features | platform.entitlements.manage | Platform | - | Feature[] | Admin / Features | Registered catalog |
| POST | /platform/entitlements/features | platform.entitlements.manage | Platform | key,name,kind,unit? | Feature | Admin / Features | Unique key |
| POST | /platform/entitlements/plan-grants | platform.entitlements.manage | Platform | plan_version_id,feature_id,enabled,quota? | PlanGrant | Admin / Plan grants | Only unpublished version; Billing required for this operation |
| PUT | /platform/entitlements/tenants/{id}/grants/{feature_id} | platform.entitlements.manage | Platform | enabled,quota?,expires_at?,reason | TenantGrant | Admin / Overrides | Audited override |
| GET | T/entitlements | entitlements.read | Owner,Admin,Member | - | EffectiveGrant[] | Console / Entitlements | Effective state and reason |

## Business rules and state transitions
Missing grant denies metered/paid feature. Explicit unexpired tenant override takes precedence over plan grant, but suspension, emergency flag and overdue restriction cannot be bypassed. Without Billing use explicit tenant grants. Quota reservation atomic with business write; Usage Metering required for consumption quotas. No grant substitutes permission.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **ENTITLEMENTS-01:** Given the permitted actor and valid state, `GET /platform/entitlements/features` satisfies: Registered catalog. Verify response, persisted invariant and corresponding Admin / Features state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ENTITLEMENTS-02:** Given the permitted actor and valid state, `POST /platform/entitlements/features` satisfies: Unique key. Verify response, persisted invariant and corresponding Admin / Features state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ENTITLEMENTS-03:** Given the permitted actor and valid state, `POST /platform/entitlements/plan-grants` satisfies: Only unpublished version; Billing required for this operation. Verify response, persisted invariant and corresponding Admin / Plan grants state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ENTITLEMENTS-04:** Given the permitted actor and valid state, `PUT /platform/entitlements/tenants/{id}/grants/{feature_id}` satisfies: Audited override. Verify response, persisted invariant and corresponding Admin / Overrides state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ENTITLEMENTS-05:** Given the permitted actor and valid state, `GET T/entitlements` satisfies: Effective state and reason. Verify response, persisted invariant and corresponding Console / Entitlements state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
