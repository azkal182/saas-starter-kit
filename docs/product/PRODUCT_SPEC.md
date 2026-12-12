# Product specification

## Goal
Reusable generic multi-tenant SaaS starter kit from which separate products can be instantiated. Each derived SaaS has its own deployment, DB, identities and tenants. One global user can belong to multiple tenants within that product. No shared centralized identity across derived SaaS products in v1.

## Scope
Five logical portals: Marketing, Auth/Account Center, Platform SaaS Admin, Tenant Console, Tenant Application generic shell. Four portals provide actual functional journeys for enabled modules; Tenant Application is an extensible authenticated product shell.

Mandatory Core: identity integration, sessions, tenant lifecycle, memberships/invitations, authorization, audit, config. Optional fully functional modules: Billing, Entitlements, Usage Metering, Notifications, Storage, Webhooks, API Keys, Feature Flags, Background Jobs, Advanced SSO. Optional means compile-time composition and validated dependencies, not unfinished stubs.

## Product principles
Self-service or invited tenant creation, tenant branding, default subdomains and verified custom domains, multiple Owners with last-owner protection, explicit owner recovery. Subscription is per tenant and distinct from tenant status. Product-specific domain modules are not included in generic starter kit.

## Non-goals
Runtime plugin marketplace; microservices; automatic recurring stored-card charging requirement; automatic trials; full deployment/SSH administration from SaaS Admin; guarantees of tenant-level PITR from shared-schema DB; implicit federation between independent products.

## Success criteria
Fresh product generated from template; tenant isolated by default; every included optional module functions end-to-end; omitted modules expose no routes/jobs/menu/migrations; all five portals usable as scoped; core security gates and backup drills evidenced.
