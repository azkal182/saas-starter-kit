# Api Keys — independent specification

## Scope and dependencies
Scoped machine principals. Depends on Core (except Core itself).

## Entities and persistence
- `api_keys`: id, tenant_id, issuer_user_id, name, prefix, secret_hash, scopes_json, expires_at, revoked_at?, last_used_at?

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | T/api-keys | api_keys.manage | Owner,Admin | - | ApiKey[] | Console / API keys | No plaintext |
| POST | T/api-keys | api_keys.manage | Owner,Admin | name,scopes,expires_at | ApiKeySecret | Console / Create key | Subset of issuer permissions |
| POST | T/api-keys/{id}/rotate | api_keys.manage | Owner,Admin | - | ApiKeySecret | Console / Rotate key | Atomic revoke old/create new |
| POST | T/api-keys/{id}/revoke | api_keys.manage | Owner,Admin | - | ApiKey | Console / Revoke key | Immediate denial |

## Business rules and state transitions
Generate 256-bit random secret; store keyed hash, constant-time verification; prefix lookup. Default expiry 90d, maximum 365d configurable. Key effective scopes intersect issuer current permissions and tenant state; no platform or ownership/security administration scopes. Never accept key on cookie-only endpoints. Rate limit per key and tenant. No secret in logs, URLs or list response.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **API_KEYS-01:** Given the permitted actor and valid state, `GET T/api-keys` satisfies: No plaintext. Verify response, persisted invariant and corresponding Console / API keys state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **API_KEYS-02:** Given the permitted actor and valid state, `POST T/api-keys` satisfies: Subset of issuer permissions. Verify response, persisted invariant and corresponding Console / Create key state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **API_KEYS-03:** Given the permitted actor and valid state, `POST T/api-keys/{id}/rotate` satisfies: Atomic revoke old/create new. Verify response, persisted invariant and corresponding Console / Rotate key state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **API_KEYS-04:** Given the permitted actor and valid state, `POST T/api-keys/{id}/revoke` satisfies: Immediate denial. Verify response, persisted invariant and corresponding Console / Revoke key state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
