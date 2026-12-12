# Data model and invariants

Primary IDs UUIDv7; time `timestamptz` UTC; exact money numeric/integer minor units with explicit currency and scale. Global tables: users, external_identity_links, tenants, platform configuration. Tenant-scoped: memberships, invitations, roles/permissions, audit entries as applicable, billing/usage/storage/webhook/API-key/flag data. Rauthy credentials live in separate logical DB.

## Key invariants
- External identity link unique `(issuer, subject)`; internal user ID immutable.
- Tenant slug/subdomain unique; verified custom hostname globally unique and cannot route before ownership validation.
- At least one active Owner for active tenant; guarded under concurrent updates.
- Invitation token hashed, recipient-bound, expires, single-use, revocable.
- Plan version and invoice issued snapshots immutable; invoice numbers unique product-wide, atomically allocated, never reused.
- Payment attempt/provider transaction references uniquely constrained; incoming event dedupe; no double settlement.
- Usage ingestion unique `(tenant, source, idempotency_key)` or equivalent stable producer identity.
- API key stores only hash, prefix and metadata; never recover plaintext.
- Outbox event ID unique; job lease/retry fields explicit.
- Tenant-scoped FKs include tenant ID; indexes lead with tenant_id where justified.

## Schema governance
ERD is companion artifact and must be reconciled with these invariants. Each slice provides migration, rollback/expand-contract plan, RLS, constraints, indexes, representative query tests and retention/deletion semantics. Do not invent statutory retention or taxes.
