# Definition of Done — every functional slice

- [ ] Acceptance criteria demonstrate complete user journey in the relevant portal.
- [ ] Backend AND frontend implemented in the same slice; no permanent mock data.
- [ ] OpenAPI reviewed first, implementation matches, TypeScript client regenerated.
- [ ] Schema/migrations/indexes/RLS/constraints tested on PostgreSQL.
- [ ] Server-side authorization, tenant isolation, entitlement and flag checks enforced.
- [ ] Loading, empty, error, forbidden, validation and success states implemented.
- [ ] Positive, negative, cross-tenant and concurrency/idempotency tests as applicable.
- [ ] Sensitive actions audited; logs/traces/metrics useful without secrets.
- [ ] Relevant quality/security gates pass and actual evidence linked.
- [ ] External provider sandbox/compatibility tests pass where feature depends on provider.
- [ ] Module disabled-composition tested where applicable.
- [ ] Operational implications and contract changes documented; no unapproved business rules.

**Definition of integrated:** React UI exercises live Rust API against PostgreSQL and a reproducible E2E journey passes. Build/compile success is not acceptance.
