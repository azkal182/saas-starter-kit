# Advanced Sso — independent specification

## Scope and dependencies
Enterprise OIDC federation through Rauthy. Depends on Core (except Core itself).

## Entities and persistence
- `sso_connections`: id, tenant_id, issuer, client_id, encrypted_client_secret, status, verified_at?, provider_ref?
- `sso_identity_links`: id, tenant_id, user_id, issuer, subject; unique tenant+issuer+subject

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | T/sso/connections | sso.manage | Owner | - | Connection[] | Console / Enterprise SSO | Redacted secrets |
| POST | T/sso/connections | sso.manage | Owner | issuer,client_id,client_secret | Connection | Console / Enterprise SSO | Verified HTTPS issuer, reauth |
| POST | T/sso/connections/{id}/test | sso.manage | Owner | - | Operation | Console / Test login | Rauthy integration gate |
| POST | T/sso/connections/{id}/enable | sso.manage | Owner | - | Connection | Console / Enterprise SSO | Successful test required |
| POST | T/sso/connections/{id}/disable | sso.manage | Owner | - | Connection | Console / Enterprise SSO | Revoke affected sessions |
| POST | T/sso/connections/{id}/rotate | sso.manage | Owner | client_secret | Connection | Console / Enterprise SSO | Re-test before activation |

## Business rules and state transitions
Mandatory spike before implementation: prove tenant-specific federation via Rauthy, issuer routing, subject mapping, optional MFA/passkeys and logout. No parallel IdP or email-only linking; explicit verified account linking and active membership required; no automatic JIT membership. Default SSO optional, password login remains available. If spike fails, module blocked pending approved ADR; no mock completion.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **ADVANCED_SSO-01:** Given the permitted actor and valid state, `GET T/sso/connections` satisfies: Redacted secrets. Verify response, persisted invariant and corresponding Console / Enterprise SSO state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ADVANCED_SSO-02:** Given the permitted actor and valid state, `POST T/sso/connections` satisfies: Verified HTTPS issuer, reauth. Verify response, persisted invariant and corresponding Console / Enterprise SSO state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ADVANCED_SSO-03:** Given the permitted actor and valid state, `POST T/sso/connections/{id}/test` satisfies: Rauthy integration gate. Verify response, persisted invariant and corresponding Console / Test login state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ADVANCED_SSO-04:** Given the permitted actor and valid state, `POST T/sso/connections/{id}/enable` satisfies: Successful test required. Verify response, persisted invariant and corresponding Console / Enterprise SSO state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ADVANCED_SSO-05:** Given the permitted actor and valid state, `POST T/sso/connections/{id}/disable` satisfies: Revoke affected sessions. Verify response, persisted invariant and corresponding Console / Enterprise SSO state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **ADVANCED_SSO-06:** Given the permitted actor and valid state, `POST T/sso/connections/{id}/rotate` satisfies: Re-test before activation. Verify response, persisted invariant and corresponding Console / Enterprise SSO state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
