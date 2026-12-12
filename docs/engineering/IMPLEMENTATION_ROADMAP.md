# Vertical slice roadmap

This is a new execution baseline, not a claim to reproduce an unavailable external roadmap. Each slice includes UI + API + DB + tests; dependencies may overlap, never batch all backend first.

| Slice | Integrated outcome | Gate |
|---|---|---|
| 0 | Repo, Compose, CI, five portal shells, OpenAPI/client pipeline | Local smoke |
| 1 | Rauthy login, account/security UI, session revocation | OIDC spike |
| 2 | Tenant creation, provisioning, admin and console | RLS tests |
| 3 | Invitations, roles, membership, ownership | Cross-tenant tests |
| 4 | Branding, domains, suspension, deletion/recovery | TLS and lifecycle tests |
| 5 | Background Jobs UI and worker; Entitlements catalog/UI | Composition tests |
| 6 | Billing plans, invoices, manual payment and UI | Financial invariants |
| 7 | Midtrans checkout/reconcile/refund UI | Sandbox spike |
| 8 | Renewal, grace, cancellation, entitlement restrictions | Clock-based E2E |
| 9 | Usage ingestion and dashboard | Dedup/quota tests |
| 10 | Notifications templates/delivery UI | SMTP test |
| 11 | Storage upload/download UI | S3 test |
| 12 | Webhook endpoint/delivery UI | SSRF/signature tests |
| 13 | API keys and flags UI | Revocation/precedence tests |
| 14 | Advanced SSO configuration/login | Mandatory early federation spike |
| 15 | Full/minimal product template, staging, recovery drill | Release gates |

Run federation and Midtrans feasibility spikes early in Slice 0/1, not after full development.
