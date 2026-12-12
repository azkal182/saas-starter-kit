# Webhooks — independent specification

## Scope and dependencies
Signed outgoing event delivery. Depends on Core (except Core itself) and BACKGROUND_JOBS.

## Entities and persistence
- `webhook_endpoints`: id, tenant_id, url, encrypted_secret, status, event_types_json
- `webhook_deliveries`: id, tenant_id, endpoint_id, event_id, status, attempts, next_attempt_at?, response_code?, last_error?

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | T/webhooks/endpoints | webhooks.manage | Owner,Admin | - | Endpoint[] | Console / Webhooks | Redact secret |
| POST | T/webhooks/endpoints | webhooks.manage | Owner,Admin | url,event_types | EndpointSecret | Console / Webhooks | HTTPS and SSRF checks |
| PATCH | T/webhooks/endpoints/{id} | webhooks.manage | Owner,Admin | url,event_types,enabled | Endpoint | Console / Webhooks | Revalidate destination |
| POST | T/webhooks/endpoints/{id}/rotate | webhooks.manage | Owner,Admin | - | EndpointSecret | Console / Webhooks | Show secret once |
| POST | T/webhooks/endpoints/{id}/test | webhooks.manage | Owner,Admin | - | Delivery | Console / Webhooks | Test event only |
| GET | T/webhooks/deliveries | webhooks.manage | Owner,Admin | - | Delivery[] | Console / Delivery history | Bounded response metadata |
| POST | T/webhooks/deliveries/{id}/replay | webhooks.manage | Owner,Admin | - | Delivery | Console / Delivery history | Dead-letter only; preserve event ID |

## Business rules and state transitions
HMAC-SHA256 over timestamp + dot + exact body; headers X-Event-Id, X-Webhook-Timestamp, X-Webhook-Signature. Receiver verifies within 5m and dedupes event ID. HTTPS only, reject private/link-local/loopback addresses including DNS rebinding, no redirects, bounded timeout/body. Ten total attempts within 24h; 2xx success, retry transient failures, permanent 4xx except 408/429 dead-letter. Disabled endpoint stops future sends. At-least-once, no ordering guarantee.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **WEBHOOKS-01:** Given the permitted actor and valid state, `GET T/webhooks/endpoints` satisfies: Redact secret. Verify response, persisted invariant and corresponding Console / Webhooks state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **WEBHOOKS-02:** Given the permitted actor and valid state, `POST T/webhooks/endpoints` satisfies: HTTPS and SSRF checks. Verify response, persisted invariant and corresponding Console / Webhooks state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **WEBHOOKS-03:** Given the permitted actor and valid state, `PATCH T/webhooks/endpoints/{id}` satisfies: Revalidate destination. Verify response, persisted invariant and corresponding Console / Webhooks state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **WEBHOOKS-04:** Given the permitted actor and valid state, `POST T/webhooks/endpoints/{id}/rotate` satisfies: Show secret once. Verify response, persisted invariant and corresponding Console / Webhooks state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **WEBHOOKS-05:** Given the permitted actor and valid state, `POST T/webhooks/endpoints/{id}/test` satisfies: Test event only. Verify response, persisted invariant and corresponding Console / Webhooks state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **WEBHOOKS-06:** Given the permitted actor and valid state, `GET T/webhooks/deliveries` satisfies: Bounded response metadata. Verify response, persisted invariant and corresponding Console / Delivery history state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **WEBHOOKS-07:** Given the permitted actor and valid state, `POST T/webhooks/deliveries/{id}/replay` satisfies: Dead-letter only; preserve event ID. Verify response, persisted invariant and corresponding Console / Delivery history state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
