# REST API contract

Base `/api/v1`. OpenAPI contract-first: review contract diff before backend/frontend implementation; verify implementation against spec and regenerate TS client in CI. Areas: `/account`, `/platform`, `/tenants/{tenant_id}/...`, provider callback endpoints, restricted internal operations. Server verifies route tenant and host/session membership; never trust arbitrary tenant header.

## Standard behavior
RFC 9457 Problem Details errors with stable machine-readable `type`, `title`, `status`, `detail`, `instance`, correlation ID extension. Typed request/response schemas, auth requirements, permission and entitlement annotations, versioning and examples. Cursor pagination default 25/max 100, opaque stable cursor, allowlisted sort fields and typed filters, optional total count. For each mutation document idempotency key semantics, concurrency/optimistic version handling, and explicit error statuses.

## Endpoint inventory to specify per slice
Account: profile, sessions, revoke, tenant list/switch, invitations, deletion request.
Platform: tenant search/status/recovery, users, audits, module/plan administration.
Tenant: settings/branding/domains, memberships/invitations/roles, deletion/recovery, billing, module-specific operations.
Billing: plans, subscriptions, invoices, payment attempts, manual verification, Midtrans initiate/reconcile; callbacks under integration route.
Others: usage, storage signing/metadata, webhook endpoints/deliveries, API key rotation, feature flags, notification templates/deliveries, job operations as permitted, enterprise SSO configuration.

Do not fabricate complete field-level OpenAPI schemas from this inventory; each vertical slice authors and reviews its concrete contract before implementation. The package provides binding conventions and required behavior, not an already executable OpenAPI file.
