# API operation catalog

`T` = `/tenants/{tenant_id}`. All paths prefixed `/api/v1`. Module specs define guards and acceptance IDs.

| Module | Method | Path | Permission | Actor | Request | Response | UI |
|---|---|---|---|---|---|---|---|
| CORE | GET | /account/profile | self | Self | - | User | Account / Profile |
| CORE | PATCH | /account/profile | self | Self | display_name | User | Account / Profile |
| CORE | GET | /account/sessions | self | Self | - | Session[] | Account / Security |
| CORE | POST | /account/sessions/{id}/revoke | self | Self | - | Session | Account / Security |
| CORE | GET | /account/tenants | self | Self | - | Tenant[] | Account / Workspaces |
| CORE | POST | /account/tenant-switch | self | Self | tenant_id | Tenant | Account / Switcher |
| CORE | POST | /account/delete | self | Self | - | Operation | Account / Delete |
| CORE | POST | /account/tenants | self | Self | name,slug | Tenant | Account / Create workspace |
| CORE | POST | /account/invitations/accept | self | Self | token | Membership | Account / Invitation |
| CORE | GET | /platform/tenants | platform.tenants.read | Platform | - | Tenant[] | Admin / Tenants |
| CORE | POST | /platform/tenants | platform.tenants.manage | Platform | name,slug,owner_id | Tenant | Admin / Tenants |
| CORE | POST | /platform/tenants/{id}/suspend | platform.tenants.manage | Platform | reason | Tenant | Admin / Tenants |
| CORE | POST | /platform/tenants/{id}/reactivate | platform.tenants.manage | Platform | reason | Tenant | Admin / Tenants |
| CORE | POST | /platform/tenants/{id}/recover-owner | platform.tenants.recover | Platform | user_id,reason,evidence_ref | Tenant | Admin / Recovery |
| CORE | GET | /platform/users | platform.users.read | Platform | - | User[] | Admin / Users |
| CORE | GET | /platform/audit | platform.audit.read | Platform | - | AuditEntry[] | Admin / Audit |
| CORE | GET | /platform/settings | platform.settings.manage | Platform | - | Setting[] | Admin / Settings |
| CORE | PATCH | /platform/settings/{id} | platform.settings.manage | Platform | value,version | Setting | Admin / Settings |
| CORE | GET | T/settings | tenant.settings.read | Owner,Admin | - | Tenant | Console / Settings |
| CORE | PATCH | T/settings | tenant.settings.manage | Owner,Admin | name,slug,branding,version | Tenant | Console / Settings |
| CORE | GET | T/memberships | tenant.members.read | Owner,Admin | - | Membership[] | Console / Members |
| CORE | POST | T/invitations | tenant.members.manage | Owner,Admin | email,role_id | Invitation | Console / Invitations |
| CORE | GET | T/invitations | tenant.members.read | Owner,Admin | - | Invitation[] | Console / Invitations |
| CORE | POST | T/invitations/{id}/revoke | tenant.members.manage | Owner,Admin | - | Invitation | Console / Invitations |
| CORE | POST | T/memberships/{id}/suspend | tenant.members.manage | Owner,Admin | - | Membership | Console / Members |
| CORE | POST | T/memberships/{id}/reactivate | tenant.members.manage | Owner,Admin | - | Membership | Console / Members |
| CORE | POST | T/memberships/{id}/revoke | tenant.members.manage | Owner,Admin | - | Membership | Console / Members |
| CORE | GET | T/roles | tenant.roles.read | Owner,Admin | - | Role[] | Console / Roles |
| CORE | POST | T/roles | tenant.roles.manage | Owner | name,permissions | Role | Console / Roles |
| CORE | PATCH | T/roles/{id} | tenant.roles.manage | Owner | permissions,version | Role | Console / Roles |
| CORE | PUT | T/memberships/{id}/roles | tenant.roles.manage | Owner | role_ids | Membership | Console / Roles |
| CORE | POST | T/ownership/transfer | tenant.ownership.transfer | Owner | user_id | Membership | Console / Ownership |
| CORE | GET | T/domains | tenant.domains.manage | Owner,Admin | - | Domain[] | Console / Domains |
| CORE | POST | T/domains | tenant.domains.manage | Owner,Admin | hostname | Domain | Console / Domains |
| CORE | POST | T/domains/{id}/verify | tenant.domains.manage | Owner,Admin | - | Domain | Console / Domains |
| CORE | DELETE | T/domains/{id} | tenant.domains.manage | Owner,Admin | - | Empty | Console / Domains |
| CORE | POST | T/deletion | tenant.delete | Owner | - | Tenant | Console / Danger zone |
| CORE | POST | T/recovery | tenant.recover | Owner | - | Tenant | Console / Recovery |
| CORE | GET | T/audit | tenant.audit.read | Owner,Admin | - | AuditEntry[] | Console / Audit |
| BILLING | GET | /platform/billing/plans | platform.billing.manage | Platform | - | Plan[] | Admin / Plans |
| BILLING | POST | /platform/billing/plans | platform.billing.manage | Platform | code,name | Plan | Admin / Plans |
| BILLING | POST | /platform/billing/plans/{id}/versions | platform.billing.manage | Platform | currency,monthly_amount_minor,yearly_amount_minor | PlanVersion | Admin / Plans |
| BILLING | GET | T/billing/plans | billing.read | Owner,Admin | - | PlanVersion[] | Console / Plans |
| BILLING | GET | T/billing/subscription | billing.read | Owner,Admin | - | Subscription | Console / Subscription |
| BILLING | POST | T/billing/subscription | billing.manage | Owner | plan_version_id,interval | Subscription | Console / Plans |
| BILLING | POST | T/billing/subscription/change | billing.manage | Owner | plan_version_id,interval | Subscription | Console / Subscription |
| BILLING | POST | T/billing/subscription/cancel | billing.manage | Owner | - | Subscription | Console / Subscription |
| BILLING | POST | T/billing/subscription/resume | billing.manage | Owner | - | Subscription | Console / Subscription |
| BILLING | GET | T/billing/invoices | billing.read | Owner,Admin | - | Invoice[] | Console / Invoices |
| BILLING | GET | T/billing/invoices/{id} | billing.read | Owner,Admin | - | Invoice | Console / Invoice detail |
| BILLING | POST | T/billing/invoices/{id}/payments | billing.pay | Owner,Admin | provider,reference? | PaymentAttempt | Console / Checkout |
| BILLING | GET | T/billing/payments | billing.read | Owner,Admin | - | PaymentAttempt[] | Console / Payments |
| BILLING | GET | /platform/billing/payments | platform.billing.verify | Platform | - | PaymentAttempt[] | Admin / Payment review |
| BILLING | POST | /platform/billing/payments/{id}/verify | platform.billing.verify | Platform | decision,reference,reason | PaymentAttempt | Admin / Payment review |
| BILLING | POST | /platform/billing/payments/{id}/reconcile | platform.billing.verify | Platform | - | PaymentAttempt | Admin / Reconcile |
| BILLING | POST | /platform/billing/payments/{id}/refunds | platform.billing.refund | Platform | amount_minor,reason | Refund | Admin / Refunds |
| BILLING | POST | /platform/billing/invoices/{id}/adjustments | platform.billing.refund | Platform | amount_minor,reason | Adjustment | Admin / Adjustments |
| BILLING | POST | /integrations/midtrans/notifications | provider.signature | Provider | provider_payload | Empty | None / Integration |
| ENTITLEMENTS | GET | /platform/entitlements/features | platform.entitlements.manage | Platform | - | Feature[] | Admin / Features |
| ENTITLEMENTS | POST | /platform/entitlements/features | platform.entitlements.manage | Platform | key,name,kind,unit? | Feature | Admin / Features |
| ENTITLEMENTS | POST | /platform/entitlements/plan-grants | platform.entitlements.manage | Platform | plan_version_id,feature_id,enabled,quota? | PlanGrant | Admin / Plan grants |
| ENTITLEMENTS | PUT | /platform/entitlements/tenants/{id}/grants/{feature_id} | platform.entitlements.manage | Platform | enabled,quota?,expires_at?,reason | TenantGrant | Admin / Overrides |
| ENTITLEMENTS | GET | T/entitlements | entitlements.read | Owner,Admin,Member | - | EffectiveGrant[] | Console / Entitlements |
| USAGE_METERING | POST | /platform/usage/metrics | platform.usage.manage | Platform | key,unit,aggregation | Metric | Admin / Metrics |
| USAGE_METERING | POST | T/usage/events | usage.ingest | Service | metric_key,source_event_id,quantity,occurred_at | UsageEvent | None / Internal producer |
| USAGE_METERING | GET | T/usage | usage.read | Owner,Admin | - | UsageAggregate[] | Console / Usage |
| USAGE_METERING | POST | /platform/usage/recompute | platform.usage.manage | Platform | tenant_id,metric_key,window_start,window_end | Operation | Admin / Usage repair |
| NOTIFICATIONS | GET | /platform/notifications/templates | platform.notifications.manage | Platform | - | Template[] | Admin / Templates |
| NOTIFICATIONS | POST | /platform/notifications/templates | platform.notifications.manage | Platform | key,subject,body,variables | Template | Admin / Templates |
| NOTIFICATIONS | POST | /platform/notifications/test | platform.notifications.manage | Platform | template_id,recipient | Delivery | Admin / Test email |
| NOTIFICATIONS | GET | /platform/notifications/deliveries | platform.notifications.manage | Platform | - | Delivery[] | Admin / Delivery history |
| NOTIFICATIONS | POST | /platform/notifications/deliveries/{id}/replay | platform.notifications.manage | Platform | - | Delivery | Admin / Delivery history |
| NOTIFICATIONS | GET | T/notifications/deliveries | notifications.read | Owner,Admin | - | Delivery[] | Console / Notifications |
| STORAGE | GET | T/storage/objects | storage.read | Owner,Admin,Member | - | Object[] | Console / Files |
| STORAGE | POST | T/storage/uploads | storage.write | Owner,Admin | filename,content_type,size_bytes,checksum? | UploadGrant | Console / Upload |
| STORAGE | POST | T/storage/objects/{id}/complete | storage.write | Owner,Admin | - | Object | Console / Upload |
| STORAGE | POST | T/storage/objects/{id}/download | storage.read | Owner,Admin,Member | - | DownloadGrant | Console / Files |
| STORAGE | DELETE | T/storage/objects/{id} | storage.delete | Owner,Admin | - | Operation | Console / Files |
| WEBHOOKS | GET | T/webhooks/endpoints | webhooks.manage | Owner,Admin | - | Endpoint[] | Console / Webhooks |
| WEBHOOKS | POST | T/webhooks/endpoints | webhooks.manage | Owner,Admin | url,event_types | EndpointSecret | Console / Webhooks |
| WEBHOOKS | PATCH | T/webhooks/endpoints/{id} | webhooks.manage | Owner,Admin | url,event_types,enabled | Endpoint | Console / Webhooks |
| WEBHOOKS | POST | T/webhooks/endpoints/{id}/rotate | webhooks.manage | Owner,Admin | - | EndpointSecret | Console / Webhooks |
| WEBHOOKS | POST | T/webhooks/endpoints/{id}/test | webhooks.manage | Owner,Admin | - | Delivery | Console / Webhooks |
| WEBHOOKS | GET | T/webhooks/deliveries | webhooks.manage | Owner,Admin | - | Delivery[] | Console / Delivery history |
| WEBHOOKS | POST | T/webhooks/deliveries/{id}/replay | webhooks.manage | Owner,Admin | - | Delivery | Console / Delivery history |
| API_KEYS | GET | T/api-keys | api_keys.manage | Owner,Admin | - | ApiKey[] | Console / API keys |
| API_KEYS | POST | T/api-keys | api_keys.manage | Owner,Admin | name,scopes,expires_at | ApiKeySecret | Console / Create key |
| API_KEYS | POST | T/api-keys/{id}/rotate | api_keys.manage | Owner,Admin | - | ApiKeySecret | Console / Rotate key |
| API_KEYS | POST | T/api-keys/{id}/revoke | api_keys.manage | Owner,Admin | - | ApiKey | Console / Revoke key |
| FEATURE_FLAGS | GET | /platform/flags | platform.flags.manage | Platform | - | Flag[] | Admin / Flags |
| FEATURE_FLAGS | POST | /platform/flags | platform.flags.manage | Platform | key,default_enabled | Flag | Admin / Flags |
| FEATURE_FLAGS | PATCH | /platform/flags/{id} | platform.flags.manage | Platform | default_enabled,emergency_disabled,version | Flag | Admin / Flags |
| FEATURE_FLAGS | PUT | /platform/flags/{id}/tenants/{tenant_id} | platform.flags.manage | Platform | enabled | FlagOverride | Admin / Tenant overrides |
| FEATURE_FLAGS | DELETE | /platform/flags/{id}/tenants/{tenant_id} | platform.flags.manage | Platform | - | Empty | Admin / Tenant overrides |
| FEATURE_FLAGS | GET | T/flags | flags.read | Owner,Admin,Member | - | EffectiveFlag[] | Console / Feature availability |
| BACKGROUND_JOBS | GET | /platform/jobs | platform.jobs.manage | Platform | - | Job[] | Admin / Jobs |
| BACKGROUND_JOBS | POST | /platform/jobs/{id}/replay | platform.jobs.manage | Platform | - | Job | Admin / Dead letters |
| BACKGROUND_JOBS | POST | /platform/jobs/{id}/cancel | platform.jobs.manage | Platform | - | Job | Admin / Jobs |
| BACKGROUND_JOBS | GET | T/jobs | jobs.read | Owner,Admin | - | Job[] | Console / Operations |
| ADVANCED_SSO | GET | T/sso/connections | sso.manage | Owner | - | Connection[] | Console / Enterprise SSO |
| ADVANCED_SSO | POST | T/sso/connections | sso.manage | Owner | issuer,client_id,client_secret | Connection | Console / Enterprise SSO |
| ADVANCED_SSO | POST | T/sso/connections/{id}/test | sso.manage | Owner | - | Operation | Console / Test login |
| ADVANCED_SSO | POST | T/sso/connections/{id}/enable | sso.manage | Owner | - | Connection | Console / Enterprise SSO |
| ADVANCED_SSO | POST | T/sso/connections/{id}/disable | sso.manage | Owner | - | Connection | Console / Enterprise SSO |
| ADVANCED_SSO | POST | T/sso/connections/{id}/rotate | sso.manage | Owner | client_secret | Connection | Console / Enterprise SSO |
