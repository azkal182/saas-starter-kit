# Portal page inventory

Marketing: `/`, `/features`, `/pricing` (Billing only), `/faq`, `/signup` (if enabled); prerender public pages. Auth: `/login`, `/callback`, `/logout`, verification/recovery via Rauthy. Tenant Application: `/app` shell, navigation and empty dashboard; no invented product business domain. Account, Admin and Console pages below use corresponding portal route prefixes; each page requires loading, empty, forbidden, error, success states, responsive layout, accessible labels, confirmation for destructive operations and typed client. Tables use cursor pagination. Forms use Zod/RHF; server remains authority.

| Screen | Data/actions |
|---|---|
| Account / Profile | GET /account/profile; PATCH /account/profile |
| Account / Security | GET /account/sessions; POST /account/sessions/{id}/revoke |
| Account / Workspaces | GET /account/tenants |
| Account / Switcher | POST /account/tenant-switch |
| Account / Delete | POST /account/delete |
| Account / Create workspace | POST /account/tenants |
| Account / Invitation | POST /account/invitations/accept |
| Admin / Tenants | GET /platform/tenants; POST /platform/tenants; POST /platform/tenants/{id}/suspend; POST /platform/tenants/{id}/reactivate |
| Admin / Recovery | POST /platform/tenants/{id}/recover-owner |
| Admin / Users | GET /platform/users |
| Admin / Audit | GET /platform/audit |
| Admin / Settings | GET /platform/settings; PATCH /platform/settings/{id} |
| Console / Settings | GET T/settings; PATCH T/settings |
| Console / Members | GET T/memberships; POST T/memberships/{id}/suspend; POST T/memberships/{id}/reactivate; POST T/memberships/{id}/revoke |
| Console / Invitations | POST T/invitations; GET T/invitations; POST T/invitations/{id}/revoke |
| Console / Roles | GET T/roles; POST T/roles; PATCH T/roles/{id}; PUT T/memberships/{id}/roles |
| Console / Ownership | POST T/ownership/transfer |
| Console / Domains | GET T/domains; POST T/domains; POST T/domains/{id}/verify; DELETE T/domains/{id} |
| Console / Danger zone | POST T/deletion |
| Console / Recovery | POST T/recovery |
| Console / Audit | GET T/audit |
| Admin / Plans | GET /platform/billing/plans; POST /platform/billing/plans; POST /platform/billing/plans/{id}/versions |
| Console / Plans | GET T/billing/plans; POST T/billing/subscription |
| Console / Subscription | GET T/billing/subscription; POST T/billing/subscription/change; POST T/billing/subscription/cancel; POST T/billing/subscription/resume |
| Console / Invoices | GET T/billing/invoices |
| Console / Invoice detail | GET T/billing/invoices/{id} |
| Console / Checkout | POST T/billing/invoices/{id}/payments |
| Console / Payments | GET T/billing/payments |
| Admin / Payment review | GET /platform/billing/payments; POST /platform/billing/payments/{id}/verify |
| Admin / Reconcile | POST /platform/billing/payments/{id}/reconcile |
| Admin / Refunds | POST /platform/billing/payments/{id}/refunds |
| Admin / Adjustments | POST /platform/billing/invoices/{id}/adjustments |
| None / Integration | POST /integrations/midtrans/notifications |
| Admin / Features | GET /platform/entitlements/features; POST /platform/entitlements/features |
| Admin / Plan grants | POST /platform/entitlements/plan-grants |
| Admin / Overrides | PUT /platform/entitlements/tenants/{id}/grants/{feature_id} |
| Console / Entitlements | GET T/entitlements |
| Admin / Metrics | POST /platform/usage/metrics |
| None / Internal producer | POST T/usage/events |
| Console / Usage | GET T/usage |
| Admin / Usage repair | POST /platform/usage/recompute |
| Admin / Templates | GET /platform/notifications/templates; POST /platform/notifications/templates |
| Admin / Test email | POST /platform/notifications/test |
| Admin / Delivery history | GET /platform/notifications/deliveries; POST /platform/notifications/deliveries/{id}/replay |
| Console / Notifications | GET T/notifications/deliveries |
| Console / Files | GET T/storage/objects; POST T/storage/objects/{id}/download; DELETE T/storage/objects/{id} |
| Console / Upload | POST T/storage/uploads; POST T/storage/objects/{id}/complete |
| Console / Webhooks | GET T/webhooks/endpoints; POST T/webhooks/endpoints; PATCH T/webhooks/endpoints/{id}; POST T/webhooks/endpoints/{id}/rotate; POST T/webhooks/endpoints/{id}/test |
| Console / Delivery history | GET T/webhooks/deliveries; POST T/webhooks/deliveries/{id}/replay |
| Console / API keys | GET T/api-keys |
| Console / Create key | POST T/api-keys |
| Console / Rotate key | POST T/api-keys/{id}/rotate |
| Console / Revoke key | POST T/api-keys/{id}/revoke |
| Admin / Flags | GET /platform/flags; POST /platform/flags; PATCH /platform/flags/{id} |
| Admin / Tenant overrides | PUT /platform/flags/{id}/tenants/{tenant_id}; DELETE /platform/flags/{id}/tenants/{tenant_id} |
| Console / Feature availability | GET T/flags |
| Admin / Jobs | GET /platform/jobs; POST /platform/jobs/{id}/cancel |
| Admin / Dead letters | POST /platform/jobs/{id}/replay |
| Console / Operations | GET T/jobs |
| Console / Enterprise SSO | GET T/sso/connections; POST T/sso/connections; POST T/sso/connections/{id}/enable; POST T/sso/connections/{id}/disable; POST T/sso/connections/{id}/rotate |
| Console / Test login | POST T/sso/connections/{id}/test |
