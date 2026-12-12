# Domain event catalog

Emit only after successful committed domain transition via outbox; not every HTTP call emits an event. Canonical events below, version 1, envelope from EVENTS_AND_JOBS. Payload: entity_id, resulting status/version, tenant_id when scoped; no secrets. Consumer dedupes event_id.

| Event | Producer | Consumer |
|---|---|---|
| tenant.provisioned | Core | Notifications, Webhooks |
| tenant.suspended | Core | Sessions, Webhooks |
| tenant.reactivated | Core | Webhooks |
| tenant.deletion_requested | Core | Lifecycle executor |
| tenant.deleted | Core | Webhooks |
| membership.revoked | Core | Sessions, API Keys |
| membership.activated | Core | Notifications |
| invitation.created | Core | Notifications |
| invoice.issued | Billing | Notifications |
| invoice.paid | Billing | Entitlements, Notifications, Webhooks |
| subscription.changed | Billing | Entitlements |
| subscription.restricted | Billing | Entitlements |
| payment.exception | Billing | Platform review |
| refund.settled | Billing | Entitlements |
| entitlement.changed | Entitlements | Cache invalidation |
| usage.recorded | Usage Metering | Aggregator |
| object.ready | Storage | Webhooks |
| flag.changed | Feature Flags | Cache invalidation |
| job.dead_lettered | Background Jobs | Operations |
| sso.disabled | Advanced SSO | Sessions |
