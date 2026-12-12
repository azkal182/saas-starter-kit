---
name: saas-tenant-security
description: Implement or assess tenant isolation and security for SaaS requests, database transactions, sessions and workers; use for changes affecting their trust boundaries.
---

# Tenant isolation and security

Read `docs/architecture/TENANCY_RLS.md`, `SECURITY.md`, `AUTH_IDENTITY.md` and the relevant authorization matrix and module rules. Trace untrusted request or job context through verified host/route resolution, session and membership, server-side permission/entitlement/module/flag checks, and transaction-scoped database context. Fail closed for unknown hosts and missing or invalid tenant context. Platform authority does not imply tenant-data bypass.

For tenant-owned data, check module ownership, composite tenant foreign keys, runtime versus migration privileges, RLS and transaction-local context; workers must establish and validate their own context and pooled connections must not leak it. Where relevant inspect CSRF, token custody in the BFF, revocation, session rotation and reauthentication. Do not require MFA/passkeys or link external identity by email alone.

Verify applicable positive and negative paths against real PostgreSQL: cross-tenant access and references, missing context, runtime privileges and connection/worker reuse; add concurrency, host, auth or CSRF cases when relevant. Report actual evidence and untested boundaries rather than inferring security from configuration alone. Follow the slice's contract and update progress when evidence changes.
