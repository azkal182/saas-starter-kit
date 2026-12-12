# Tenant isolation and RLS contract

Shared PostgreSQL schema with tenant_id on tenant-owned rows. Tenant context set using transaction-local configuration (`SET LOCAL` or `set_config(..., true)`) inside each SQLx transaction after verified server-side tenant resolution. Never rely on session-level setting across pool checkouts. Runtime role lacks BYPASSRLS and table ownership privileges; use FORCE ROW LEVEL SECURITY where appropriate. Platform tables and internal operational tables have explicit separate policies.

Tenant-scoped foreign keys should include tenant_id to prevent cross-tenant references. Queries in tenant services must use tenant transaction wrapper. Workers must carry authenticated tenant context from job metadata and validate scope; never reuse connection tenant state. Unknown/unset tenant context fails closed.

## Mandatory tests
Tenant A cannot read/write/delete B; missing context denied; invalid tenant context denied; admin cannot bypass tenant policies; worker A→B pool reuse safe; cross-tenant FK fails; concurrent tenant switch safe; migration/runtime roles properly separated; direct SQL privilege checks. Use real PostgreSQL, not SQLite mocks.
