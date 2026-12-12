# Feature catalog and composition

| Module | v1 functional capabilities | Key dependency |
|---|---|---|
| Core | identity, sessions, tenant create/suspend/delete, membership, roles, audit | foundation |
| Billing | plans/versions, subscriptions, invoices, manual verification, Midtrans payments/reconcile | Core, Background Jobs for scheduled tasks |
| Entitlements | feature access, quotas, overrides, plan grants | Core; Billing only for billing-driven grants |
| Usage Metering | deduped usage events and aggregates | Core; durable job capability for aggregation |
| Notifications | SMTP, templates, queue, delivery logs/retries | Core, Background Jobs |
| Storage | S3-compatible object metadata, ownership, signed URL | Core, external S3 |
| Webhooks | endpoint management, HMAC signing, delivery history/retry | Core, Background Jobs |
| API Keys | hashed scoped secrets, expiry/rotation/revoke | Core |
| Feature Flags | global/tenant override, emergency disable precedence | Core |
| Background Jobs | durable queues, leases, retries, dead letters | Foundation + PostgreSQL |
| Advanced SSO | tenant enterprise OIDC federation | Core + verified Rauthy compatibility |

Feature access requires enabled module, applicable feature flag, permission, and entitlement. A flag cannot grant permissions. Omitted modules must not break tenant provisioning or deletion. Dependency matrix is validated at build/startup; remove data only through explicit audited decommission procedure.
