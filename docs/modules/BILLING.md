# Billing — independent specification

## Scope and dependencies
Plans, subscriptions, invoices, payment and refunds. Depends on Core (except Core itself) and ENTITLEMENTS,BACKGROUND_JOBS.

## Entities and persistence
- `plans`: id, code, name, status
- `plan_versions`: id, plan_id, version, currency, monthly_amount_minor, yearly_amount_minor, published_at
- `subscriptions`: id, tenant_id, plan_version_id, status, period_start, period_end, cancel_at_period_end, next_plan_version_id?, grace_until?
- `invoices`: id, tenant_id, subscription_id, number?, status, currency, amount_minor, period_start, period_end, due_at, snapshot_json
- `payment_attempts`: id, tenant_id, invoice_id, provider, provider_ref?, status, amount_minor, currency, raw_status?, verified_at?
- `refunds`: id, tenant_id, payment_attempt_id, amount_minor, status, provider_ref?, reason
- `adjustments`: id, tenant_id, invoice_id, amount_minor, reason, created_by
- `payment_exceptions`: id, tenant_id, attempt_id, reason, status

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | /platform/billing/plans | platform.billing.manage | Platform | - | Plan[] | Admin / Plans | Include versions |
| POST | /platform/billing/plans | platform.billing.manage | Platform | code,name | Plan | Admin / Plans | Unique code |
| POST | /platform/billing/plans/{id}/versions | platform.billing.manage | Platform | currency,monthly_amount_minor,yearly_amount_minor | PlanVersion | Admin / Plans | Immutable published version |
| GET | T/billing/plans | billing.read | Owner,Admin | - | PlanVersion[] | Console / Plans | Published only |
| GET | T/billing/subscription | billing.read | Owner,Admin | - | Subscription | Console / Subscription | Current status and grace |
| POST | T/billing/subscription | billing.manage | Owner | plan_version_id,interval | Subscription | Console / Plans | One live subscription |
| POST | T/billing/subscription/change | billing.manage | Owner | plan_version_id,interval | Subscription | Console / Subscription | Next period only |
| POST | T/billing/subscription/cancel | billing.manage | Owner | - | Subscription | Console / Subscription | Schedule at period end |
| POST | T/billing/subscription/resume | billing.manage | Owner | - | Subscription | Console / Subscription | Undo scheduled cancel before effective date |
| GET | T/billing/invoices | billing.read | Owner,Admin | - | Invoice[] | Console / Invoices | Immutable snapshots |
| GET | T/billing/invoices/{id} | billing.read | Owner,Admin | - | Invoice | Console / Invoice detail | Exact amounts |
| POST | T/billing/invoices/{id}/payments | billing.pay | Owner,Admin | provider,reference? | PaymentAttempt | Console / Checkout | Server calculates amount; manual or Midtrans |
| GET | T/billing/payments | billing.read | Owner,Admin | - | PaymentAttempt[] | Console / Payments | No provider secrets |
| GET | /platform/billing/payments | platform.billing.verify | Platform | - | PaymentAttempt[] | Admin / Payment review | Financial metadata only |
| POST | /platform/billing/payments/{id}/verify | platform.billing.verify | Platform | decision,reference,reason | PaymentAttempt | Admin / Payment review | Manual evidence and distinct submitter |
| POST | /platform/billing/payments/{id}/reconcile | platform.billing.verify | Platform | - | PaymentAttempt | Admin / Reconcile | Verified provider status |
| POST | /platform/billing/payments/{id}/refunds | platform.billing.refund | Platform | amount_minor,reason | Refund | Admin / Refunds | No over-refund; provider confirmation |
| POST | /platform/billing/invoices/{id}/adjustments | platform.billing.refund | Platform | amount_minor,reason | Adjustment | Admin / Adjustments | Original invoice immutable |
| POST | /integrations/midtrans/notifications | provider.signature | Provider | provider_payload | Empty | None / Integration | Verify and reconcile before settlement |

## Business rules and state transitions
IDR default; integer minor units, currency-specific exponent; no floating point. No trial, no proration, no partial payment, no automatic card charge. Renewal invoice issued at period boundary, default due immediately; grace default 7 days configurable. Paid period uses UTC calendar month/year with end-of-month clamp. Plan version snapshot immutable. Cancellation effective at paid period end; pending renewal void if not settled. Late verified payment for still eligible unpaid period restores access only for that period; cancelled/void/expired period or duplicate settlement records payment exception, no automatic reactivation, authorized refund/reconciliation. Never discard verified money. Failed/expired attempt can settle on authoritative evidence; settled cannot regress. Refunds separate; full refund of current paid period restricts paid grants, partial refund leaves grants unchanged; no automatic tenant suspension. Tax and fees default zero/not calculated by generic template; derived product must configure applicable legal treatment before commercial launch. Manual evidence reference required; proof file optional with Storage. Midtrans spike determines actual provider schema/signature; separate secrets, no invented gateway contract.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **BILLING-01:** Given the permitted actor and valid state, `GET /platform/billing/plans` satisfies: Include versions. Verify response, persisted invariant and corresponding Admin / Plans state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-02:** Given the permitted actor and valid state, `POST /platform/billing/plans` satisfies: Unique code. Verify response, persisted invariant and corresponding Admin / Plans state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-03:** Given the permitted actor and valid state, `POST /platform/billing/plans/{id}/versions` satisfies: Immutable published version. Verify response, persisted invariant and corresponding Admin / Plans state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-04:** Given the permitted actor and valid state, `GET T/billing/plans` satisfies: Published only. Verify response, persisted invariant and corresponding Console / Plans state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-05:** Given the permitted actor and valid state, `GET T/billing/subscription` satisfies: Current status and grace. Verify response, persisted invariant and corresponding Console / Subscription state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-06:** Given the permitted actor and valid state, `POST T/billing/subscription` satisfies: One live subscription. Verify response, persisted invariant and corresponding Console / Plans state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-07:** Given the permitted actor and valid state, `POST T/billing/subscription/change` satisfies: Next period only. Verify response, persisted invariant and corresponding Console / Subscription state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-08:** Given the permitted actor and valid state, `POST T/billing/subscription/cancel` satisfies: Schedule at period end. Verify response, persisted invariant and corresponding Console / Subscription state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-09:** Given the permitted actor and valid state, `POST T/billing/subscription/resume` satisfies: Undo scheduled cancel before effective date. Verify response, persisted invariant and corresponding Console / Subscription state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-10:** Given the permitted actor and valid state, `GET T/billing/invoices` satisfies: Immutable snapshots. Verify response, persisted invariant and corresponding Console / Invoices state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-11:** Given the permitted actor and valid state, `GET T/billing/invoices/{id}` satisfies: Exact amounts. Verify response, persisted invariant and corresponding Console / Invoice detail state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-12:** Given the permitted actor and valid state, `POST T/billing/invoices/{id}/payments` satisfies: Server calculates amount; manual or Midtrans. Verify response, persisted invariant and corresponding Console / Checkout state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-13:** Given the permitted actor and valid state, `GET T/billing/payments` satisfies: No provider secrets. Verify response, persisted invariant and corresponding Console / Payments state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-14:** Given the permitted actor and valid state, `GET /platform/billing/payments` satisfies: Financial metadata only. Verify response, persisted invariant and corresponding Admin / Payment review state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-15:** Given the permitted actor and valid state, `POST /platform/billing/payments/{id}/verify` satisfies: Manual evidence and distinct submitter. Verify response, persisted invariant and corresponding Admin / Payment review state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-16:** Given the permitted actor and valid state, `POST /platform/billing/payments/{id}/reconcile` satisfies: Verified provider status. Verify response, persisted invariant and corresponding Admin / Reconcile state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-17:** Given the permitted actor and valid state, `POST /platform/billing/payments/{id}/refunds` satisfies: No over-refund; provider confirmation. Verify response, persisted invariant and corresponding Admin / Refunds state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-18:** Given the permitted actor and valid state, `POST /platform/billing/invoices/{id}/adjustments` satisfies: Original invoice immutable. Verify response, persisted invariant and corresponding Admin / Adjustments state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **BILLING-19:** Given the permitted actor and valid state, `POST /integrations/midtrans/notifications` satisfies: Verify and reconcile before settlement. Verify response, persisted invariant and corresponding None / Integration state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
