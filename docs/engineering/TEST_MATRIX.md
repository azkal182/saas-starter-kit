# Acceptance test matrix

Each row requires real PostgreSQL integration and UI E2E where applicable, plus state, audit and idempotency assertions.

| ID | Operation | Positive assertion | Negative assertion |
|---|---|---|---|
| CORE-01 | GET `/account/profile` | Return only own profile | Denied without self; wrong tenant denied where scoped |
| CORE-02 | PATCH `/account/profile` | Email change through IdP only | Denied without self; wrong tenant denied where scoped |
| CORE-03 | GET `/account/sessions` | Never return token material | Denied without self; wrong tenant denied where scoped |
| CORE-04 | POST `/account/sessions/{id}/revoke` | Revoke own session immediately | Denied without self; wrong tenant denied where scoped |
| CORE-05 | GET `/account/tenants` | Only active memberships, show tenant status | Denied without self; wrong tenant denied where scoped |
| CORE-06 | POST `/account/tenant-switch` | Recheck membership and rotate session context | Denied without self; wrong tenant denied where scoped |
| CORE-07 | POST `/account/delete` | Reauth; block last owner; revoke sessions | Denied without self; wrong tenant denied where scoped |
| CORE-08 | POST `/account/tenants` | Self-service policy; durable provisioning | Denied without self; wrong tenant denied where scoped |
| CORE-09 | POST `/account/invitations/accept` | Verified recipient; consume atomically | Denied without self; wrong tenant denied where scoped |
| CORE-10 | GET `/platform/tenants` | Metadata only | Denied without platform.tenants.read; wrong tenant denied where scoped |
| CORE-11 | POST `/platform/tenants` | Verified owner; idempotent provisioning | Denied without platform.tenants.manage; wrong tenant denied where scoped |
| CORE-12 | POST `/platform/tenants/{id}/suspend` | Audit; business writes blocked | Denied without platform.tenants.manage; wrong tenant denied where scoped |
| CORE-13 | POST `/platform/tenants/{id}/reactivate` | Only suspended tenant | Denied without platform.tenants.manage; wrong tenant denied where scoped |
| CORE-14 | POST `/platform/tenants/{id}/recover-owner` | Verified evidence; no business data bypass | Denied without platform.tenants.recover; wrong tenant denied where scoped |
| CORE-15 | GET `/platform/users` | Minimal metadata | Denied without platform.users.read; wrong tenant denied where scoped |
| CORE-16 | GET `/platform/audit` | Platform scope only | Denied without platform.audit.read; wrong tenant denied where scoped |
| CORE-17 | GET `/platform/settings` | No secrets | Denied without platform.settings.manage; wrong tenant denied where scoped |
| CORE-18 | PATCH `/platform/settings/{id}` | Allowlisted keys | Denied without platform.settings.manage; wrong tenant denied where scoped |
| CORE-19 | GET `T/settings` | Tenant scoped | Denied without tenant.settings.read; wrong tenant denied where scoped |
| CORE-20 | PATCH `T/settings` | Unique slug; audit | Denied without tenant.settings.manage; wrong tenant denied where scoped |
| CORE-21 | GET `T/memberships` | Tenant scoped | Denied without tenant.members.read; wrong tenant denied where scoped |
| CORE-22 | POST `T/invitations` | Cannot delegate beyond own authority | Denied without tenant.members.manage; wrong tenant denied where scoped |
| CORE-23 | GET `T/invitations` | No token in list | Denied without tenant.members.read; wrong tenant denied where scoped |
| CORE-24 | POST `T/invitations/{id}/revoke` | Pending only | Denied without tenant.members.manage; wrong tenant denied where scoped |
| CORE-25 | POST `T/memberships/{id}/suspend` | Protect last owner | Denied without tenant.members.manage; wrong tenant denied where scoped |
| CORE-26 | POST `T/memberships/{id}/reactivate` | Suspended only | Denied without tenant.members.manage; wrong tenant denied where scoped |
| CORE-27 | POST `T/memberships/{id}/revoke` | Immediate denial; retain history | Denied without tenant.members.manage; wrong tenant denied where scoped |
| CORE-28 | GET `T/roles` | Registered permissions only | Denied without tenant.roles.read; wrong tenant denied where scoped |
| CORE-29 | POST `T/roles` | No platform permissions | Denied without tenant.roles.manage; wrong tenant denied where scoped |
| CORE-30 | PATCH `T/roles/{id}` | Protected roles immutable | Denied without tenant.roles.manage; wrong tenant denied where scoped |
| CORE-31 | PUT `T/memberships/{id}/roles` | Owner changes only via ownership workflow | Denied without tenant.roles.manage; wrong tenant denied where scoped |
| CORE-32 | POST `T/ownership/transfer` | Reauth; active target; atomic | Denied without tenant.ownership.transfer; wrong tenant denied where scoped |
| CORE-33 | GET `T/domains` | No challenge secrets after creation | Denied without tenant.domains.manage; wrong tenant denied where scoped |
| CORE-34 | POST `T/domains` | Reserve unique hostname | Denied without tenant.domains.manage; wrong tenant denied where scoped |
| CORE-35 | POST `T/domains/{id}/verify` | DNS proof and TLS readiness | Denied without tenant.domains.manage; wrong tenant denied where scoped |
| CORE-36 | DELETE `T/domains/{id}` | Disable routing before release | Denied without tenant.domains.manage; wrong tenant denied where scoped |
| CORE-37 | POST `T/deletion` | Reauth; 30 day window | Denied without tenant.delete; wrong tenant denied where scoped |
| CORE-38 | POST `T/recovery` | Restore previous state before purge | Denied without tenant.recover; wrong tenant denied where scoped |
| CORE-39 | GET `T/audit` | Tenant scope only | Denied without tenant.audit.read; wrong tenant denied where scoped |
| BILLING-01 | GET `/platform/billing/plans` | Include versions | Denied without platform.billing.manage; wrong tenant denied where scoped |
| BILLING-02 | POST `/platform/billing/plans` | Unique code | Denied without platform.billing.manage; wrong tenant denied where scoped |
| BILLING-03 | POST `/platform/billing/plans/{id}/versions` | Immutable published version | Denied without platform.billing.manage; wrong tenant denied where scoped |
| BILLING-04 | GET `T/billing/plans` | Published only | Denied without billing.read; wrong tenant denied where scoped |
| BILLING-05 | GET `T/billing/subscription` | Current status and grace | Denied without billing.read; wrong tenant denied where scoped |
| BILLING-06 | POST `T/billing/subscription` | One live subscription | Denied without billing.manage; wrong tenant denied where scoped |
| BILLING-07 | POST `T/billing/subscription/change` | Next period only | Denied without billing.manage; wrong tenant denied where scoped |
| BILLING-08 | POST `T/billing/subscription/cancel` | Schedule at period end | Denied without billing.manage; wrong tenant denied where scoped |
| BILLING-09 | POST `T/billing/subscription/resume` | Undo scheduled cancel before effective date | Denied without billing.manage; wrong tenant denied where scoped |
| BILLING-10 | GET `T/billing/invoices` | Immutable snapshots | Denied without billing.read; wrong tenant denied where scoped |
| BILLING-11 | GET `T/billing/invoices/{id}` | Exact amounts | Denied without billing.read; wrong tenant denied where scoped |
| BILLING-12 | POST `T/billing/invoices/{id}/payments` | Server calculates amount; manual or Midtrans | Denied without billing.pay; wrong tenant denied where scoped |
| BILLING-13 | GET `T/billing/payments` | No provider secrets | Denied without billing.read; wrong tenant denied where scoped |
| BILLING-14 | GET `/platform/billing/payments` | Financial metadata only | Denied without platform.billing.verify; wrong tenant denied where scoped |
| BILLING-15 | POST `/platform/billing/payments/{id}/verify` | Manual evidence and distinct submitter | Denied without platform.billing.verify; wrong tenant denied where scoped |
| BILLING-16 | POST `/platform/billing/payments/{id}/reconcile` | Verified provider status | Denied without platform.billing.verify; wrong tenant denied where scoped |
| BILLING-17 | POST `/platform/billing/payments/{id}/refunds` | No over-refund; provider confirmation | Denied without platform.billing.refund; wrong tenant denied where scoped |
| BILLING-18 | POST `/platform/billing/invoices/{id}/adjustments` | Original invoice immutable | Denied without platform.billing.refund; wrong tenant denied where scoped |
| BILLING-19 | POST `/integrations/midtrans/notifications` | Verify and reconcile before settlement | Denied without provider.signature; wrong tenant denied where scoped |
| ENTITLEMENTS-01 | GET `/platform/entitlements/features` | Registered catalog | Denied without platform.entitlements.manage; wrong tenant denied where scoped |
| ENTITLEMENTS-02 | POST `/platform/entitlements/features` | Unique key | Denied without platform.entitlements.manage; wrong tenant denied where scoped |
| ENTITLEMENTS-03 | POST `/platform/entitlements/plan-grants` | Only unpublished version; Billing required for this operation | Denied without platform.entitlements.manage; wrong tenant denied where scoped |
| ENTITLEMENTS-04 | PUT `/platform/entitlements/tenants/{id}/grants/{feature_id}` | Audited override | Denied without platform.entitlements.manage; wrong tenant denied where scoped |
| ENTITLEMENTS-05 | GET `T/entitlements` | Effective state and reason | Denied without entitlements.read; wrong tenant denied where scoped |
| USAGE_METERING-01 | POST `/platform/usage/metrics` | Default sum, nonnegative integer quantities | Denied without platform.usage.manage; wrong tenant denied where scoped |
| USAGE_METERING-02 | POST `T/usage/events` | Idempotent; mismatched duplicate conflict | Denied without usage.ingest; wrong tenant denied where scoped |
| USAGE_METERING-03 | GET `T/usage` | UTC window filters | Denied without usage.read; wrong tenant denied where scoped |
| USAGE_METERING-04 | POST `/platform/usage/recompute` | Audited rebuild | Denied without platform.usage.manage; wrong tenant denied where scoped |
| NOTIFICATIONS-01 | GET `/platform/notifications/templates` | Versioned | Denied without platform.notifications.manage; wrong tenant denied where scoped |
| NOTIFICATIONS-02 | POST `/platform/notifications/templates` | Escape substitutions | Denied without platform.notifications.manage; wrong tenant denied where scoped |
| NOTIFICATIONS-03 | POST `/platform/notifications/test` | Rate limited | Denied without platform.notifications.manage; wrong tenant denied where scoped |
| NOTIFICATIONS-04 | GET `/platform/notifications/deliveries` | Redact content | Denied without platform.notifications.manage; wrong tenant denied where scoped |
| NOTIFICATIONS-05 | POST `/platform/notifications/deliveries/{id}/replay` | Dead-letter only, audited | Denied without platform.notifications.manage; wrong tenant denied where scoped |
| NOTIFICATIONS-06 | GET `T/notifications/deliveries` | Tenant scope | Denied without notifications.read; wrong tenant denied where scoped |
| STORAGE-01 | GET `T/storage/objects` | Tenant scoped | Denied without storage.read; wrong tenant denied where scoped |
| STORAGE-02 | POST `T/storage/uploads` | Reserve quota; signed PUT | Denied without storage.write; wrong tenant denied where scoped |
| STORAGE-03 | POST `T/storage/objects/{id}/complete` | HEAD verify size/type/checksum when supported | Denied without storage.write; wrong tenant denied where scoped |
| STORAGE-04 | POST `T/storage/objects/{id}/download` | Ready only; short TTL | Denied without storage.read; wrong tenant denied where scoped |
| STORAGE-05 | DELETE `T/storage/objects/{id}` | Mark deleting then durable cleanup | Denied without storage.delete; wrong tenant denied where scoped |
| WEBHOOKS-01 | GET `T/webhooks/endpoints` | Redact secret | Denied without webhooks.manage; wrong tenant denied where scoped |
| WEBHOOKS-02 | POST `T/webhooks/endpoints` | HTTPS and SSRF checks | Denied without webhooks.manage; wrong tenant denied where scoped |
| WEBHOOKS-03 | PATCH `T/webhooks/endpoints/{id}` | Revalidate destination | Denied without webhooks.manage; wrong tenant denied where scoped |
| WEBHOOKS-04 | POST `T/webhooks/endpoints/{id}/rotate` | Show secret once | Denied without webhooks.manage; wrong tenant denied where scoped |
| WEBHOOKS-05 | POST `T/webhooks/endpoints/{id}/test` | Test event only | Denied without webhooks.manage; wrong tenant denied where scoped |
| WEBHOOKS-06 | GET `T/webhooks/deliveries` | Bounded response metadata | Denied without webhooks.manage; wrong tenant denied where scoped |
| WEBHOOKS-07 | POST `T/webhooks/deliveries/{id}/replay` | Dead-letter only; preserve event ID | Denied without webhooks.manage; wrong tenant denied where scoped |
| API_KEYS-01 | GET `T/api-keys` | No plaintext | Denied without api_keys.manage; wrong tenant denied where scoped |
| API_KEYS-02 | POST `T/api-keys` | Subset of issuer permissions | Denied without api_keys.manage; wrong tenant denied where scoped |
| API_KEYS-03 | POST `T/api-keys/{id}/rotate` | Atomic revoke old/create new | Denied without api_keys.manage; wrong tenant denied where scoped |
| API_KEYS-04 | POST `T/api-keys/{id}/revoke` | Immediate denial | Denied without api_keys.manage; wrong tenant denied where scoped |
| FEATURE_FLAGS-01 | GET `/platform/flags` | Registered flags | Denied without platform.flags.manage; wrong tenant denied where scoped |
| FEATURE_FLAGS-02 | POST `/platform/flags` | Unique key | Denied without platform.flags.manage; wrong tenant denied where scoped |
| FEATURE_FLAGS-03 | PATCH `/platform/flags/{id}` | Emergency disable dominates | Denied without platform.flags.manage; wrong tenant denied where scoped |
| FEATURE_FLAGS-04 | PUT `/platform/flags/{id}/tenants/{tenant_id}` | Audit | Denied without platform.flags.manage; wrong tenant denied where scoped |
| FEATURE_FLAGS-05 | DELETE `/platform/flags/{id}/tenants/{tenant_id}` | Restore default | Denied without platform.flags.manage; wrong tenant denied where scoped |
| FEATURE_FLAGS-06 | GET `T/flags` | Only exposed flags | Denied without flags.read; wrong tenant denied where scoped |
| BACKGROUND_JOBS-01 | GET `/platform/jobs` | Redacted payload | Denied without platform.jobs.manage; wrong tenant denied where scoped |
| BACKGROUND_JOBS-02 | POST `/platform/jobs/{id}/replay` | New linked job; safe handler only | Denied without platform.jobs.manage; wrong tenant denied where scoped |
| BACKGROUND_JOBS-03 | POST `/platform/jobs/{id}/cancel` | Queued/retry only | Denied without platform.jobs.manage; wrong tenant denied where scoped |
| BACKGROUND_JOBS-04 | GET `T/jobs` | Tenant-owned visible jobs only | Denied without jobs.read; wrong tenant denied where scoped |
| ADVANCED_SSO-01 | GET `T/sso/connections` | Redacted secrets | Denied without sso.manage; wrong tenant denied where scoped |
| ADVANCED_SSO-02 | POST `T/sso/connections` | Verified HTTPS issuer, reauth | Denied without sso.manage; wrong tenant denied where scoped |
| ADVANCED_SSO-03 | POST `T/sso/connections/{id}/test` | Rauthy integration gate | Denied without sso.manage; wrong tenant denied where scoped |
| ADVANCED_SSO-04 | POST `T/sso/connections/{id}/enable` | Successful test required | Denied without sso.manage; wrong tenant denied where scoped |
| ADVANCED_SSO-05 | POST `T/sso/connections/{id}/disable` | Revoke affected sessions | Denied without sso.manage; wrong tenant denied where scoped |
| ADVANCED_SSO-06 | POST `T/sso/connections/{id}/rotate` | Re-test before activation | Denied without sso.manage; wrong tenant denied where scoped |
