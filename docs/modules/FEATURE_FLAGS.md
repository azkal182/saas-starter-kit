# Feature Flags — independent specification

## Scope and dependencies
Global and tenant feature availability. Depends on Core (except Core itself).

## Entities and persistence
- `flags`: id, key, default_enabled, emergency_disabled, version
- `flag_overrides`: id, tenant_id, flag_id, enabled, version

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | /platform/flags | platform.flags.manage | Platform | - | Flag[] | Admin / Flags | Registered flags |
| POST | /platform/flags | platform.flags.manage | Platform | key,default_enabled | Flag | Admin / Flags | Unique key |
| PATCH | /platform/flags/{id} | platform.flags.manage | Platform | default_enabled,emergency_disabled,version | Flag | Admin / Flags | Emergency disable dominates |
| PUT | /platform/flags/{id}/tenants/{tenant_id} | platform.flags.manage | Platform | enabled | FlagOverride | Admin / Tenant overrides | Audit |
| DELETE | /platform/flags/{id}/tenants/{tenant_id} | platform.flags.manage | Platform | - | Empty | Admin / Tenant overrides | Restore default |
| GET | T/flags | flags.read | Owner,Admin,Member | - | EffectiveFlag[] | Console / Feature availability | Only exposed flags |

## Business rules and state transitions
Precedence emergency disable > tenant override > global default. Unknown registered gated feature fails closed. Absent module uses compile-time product defaults; no flag grants permission or entitlement. Invalidate cache on changes; security-sensitive operations read authoritative state.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **FEATURE_FLAGS-01:** Given the permitted actor and valid state, `GET /platform/flags` satisfies: Registered flags. Verify response, persisted invariant and corresponding Admin / Flags state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **FEATURE_FLAGS-02:** Given the permitted actor and valid state, `POST /platform/flags` satisfies: Unique key. Verify response, persisted invariant and corresponding Admin / Flags state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **FEATURE_FLAGS-03:** Given the permitted actor and valid state, `PATCH /platform/flags/{id}` satisfies: Emergency disable dominates. Verify response, persisted invariant and corresponding Admin / Flags state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **FEATURE_FLAGS-04:** Given the permitted actor and valid state, `PUT /platform/flags/{id}/tenants/{tenant_id}` satisfies: Audit. Verify response, persisted invariant and corresponding Admin / Tenant overrides state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **FEATURE_FLAGS-05:** Given the permitted actor and valid state, `DELETE /platform/flags/{id}/tenants/{tenant_id}` satisfies: Restore default. Verify response, persisted invariant and corresponding Admin / Tenant overrides state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **FEATURE_FLAGS-06:** Given the permitted actor and valid state, `GET T/flags` satisfies: Only exposed flags. Verify response, persisted invariant and corresponding Console / Feature availability state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
