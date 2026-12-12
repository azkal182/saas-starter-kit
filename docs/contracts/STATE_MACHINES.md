# Domain state machines — authoritative transitions

## Tenant
`provisioning -> active | provisioning_failed`; `provisioning_failed -> provisioning` on idempotent retry; `active <-> suspended` by authorized action; `active|suspended -> pending_deletion` after owner reauth and checks; `pending_deletion -> previous_status (active or suspended)` within 30d recovery, or `-> deleted` after purge and retention checks. Deleted terminal. Provisioning/deletion orchestrated durably; no partial active tenant.

## Invitation and membership
Invitation `pending -> accepted | expired | revoked` (terminal). Acceptance requires verified intended recipient, valid unexpired unused token, capacity/authorization and transactionally creates or validates membership. Membership `active <-> suspended`, `active|suspended -> revoked`; revoked cannot revive via login; new invitation/onboarding required. Protect last active Owner atomically.

## Subscription
`pending -> active` when eligible invoice fully settled or authorized free-plan activation; `active -> past_due` at unpaid renewal boundary; `past_due -> active` upon eligible full settlement; `active|past_due -> cancelled` when scheduled cancellation reaches period end; `active|past_due -> expired` only when entitlement/term policy warrants. `cancel_at_period_end` is scheduling metadata, **not** immediate cancelled status. Plan changes scheduled next period; no proration. Cancellation and late payments reconciled deterministically.

## Invoice
`draft -> issued`; `issued -> paid | overdue | void`; `overdue -> paid | void`. Paid/void terminal for invoice state; corrections/refunds are separate records. No partial settlement; paid only when verified full amount received. Immutable snapshot once issued; idempotent provider callbacks.

## Payment attempt
`pending -> settled | failed | expired | cancelled`; subsequent refund is separate refund entity, not erasure of settled attempt. Provider raw statuses mapped explicitly with verified evidence. Out-of-order and duplicate callbacks must not reverse settled state. Provider status verification/reconciliation resolves uncertainty.

## Job
`queued -> running -> succeeded | retry_scheduled | dead_lettered`; `retry_scheduled -> running`; cancellable only when safe. Lease expiry allows reclaim; handler idempotent. Retry count and terminal reason persisted.

## Cross-cutting
Transitions check current state + permission + tenant + guards inside transaction; concurrent conflicting transitions use locks/optimistic concurrency and idempotency keys. Do not invent tax/financial exception handling; surface as explicit product configuration/ADR.

Verified late settlement may transition failed/expired/cancelled attempt to settled; if invoice is void/paid or subscription no longer eligible, create payment exception, never silently reactivate. See Billing. Core lifecycle executor is mandatory even without optional Background Jobs.
