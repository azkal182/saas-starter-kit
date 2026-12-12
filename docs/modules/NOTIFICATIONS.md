# Notifications — independent specification

## Scope and dependencies
SMTP delivery and templates. Depends on Core (except Core itself) and BACKGROUND_JOBS.

## Entities and persistence
- `notification_templates`: id, tenant_id?, key, version, subject, body, variables_json
- `notification_deliveries`: id, tenant_id?, template_id, recipient, status, attempts, next_attempt_at?, last_error?

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | /platform/notifications/templates | platform.notifications.manage | Platform | - | Template[] | Admin / Templates | Versioned |
| POST | /platform/notifications/templates | platform.notifications.manage | Platform | key,subject,body,variables | Template | Admin / Templates | Escape substitutions |
| POST | /platform/notifications/test | platform.notifications.manage | Platform | template_id,recipient | Delivery | Admin / Test email | Rate limited |
| GET | /platform/notifications/deliveries | platform.notifications.manage | Platform | - | Delivery[] | Admin / Delivery history | Redact content |
| POST | /platform/notifications/deliveries/{id}/replay | platform.notifications.manage | Platform | - | Delivery | Admin / Delivery history | Dead-letter only, audited |
| GET | T/notifications/deliveries | notifications.read | Owner,Admin | - | Delivery[] | Console / Notifications | Tenant scope |

## Business rules and state transitions
SMTP only baseline; five total attempts including initial, exponential backoff with jitter (base 60s, cap 1h). Permanent invalid recipient dead-letters immediately. Template version pinned at enqueue; secrets never in variables/logs. Transactional notifications cannot be disabled by marketing preference; marketing opt-in only. Replay creates linked new delivery, not reset history.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **NOTIFICATIONS-01:** Given the permitted actor and valid state, `GET /platform/notifications/templates` satisfies: Versioned. Verify response, persisted invariant and corresponding Admin / Templates state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **NOTIFICATIONS-02:** Given the permitted actor and valid state, `POST /platform/notifications/templates` satisfies: Escape substitutions. Verify response, persisted invariant and corresponding Admin / Templates state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **NOTIFICATIONS-03:** Given the permitted actor and valid state, `POST /platform/notifications/test` satisfies: Rate limited. Verify response, persisted invariant and corresponding Admin / Test email state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **NOTIFICATIONS-04:** Given the permitted actor and valid state, `GET /platform/notifications/deliveries` satisfies: Redact content. Verify response, persisted invariant and corresponding Admin / Delivery history state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **NOTIFICATIONS-05:** Given the permitted actor and valid state, `POST /platform/notifications/deliveries/{id}/replay` satisfies: Dead-letter only, audited. Verify response, persisted invariant and corresponding Admin / Delivery history state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **NOTIFICATIONS-06:** Given the permitted actor and valid state, `GET T/notifications/deliveries` satisfies: Tenant scope. Verify response, persisted invariant and corresponding Console / Notifications state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
