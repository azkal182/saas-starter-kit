# Mandatory technical spikes — execution gates

**Not executed by writing this document.** Each spike requires runnable test, logs/evidence, supported versions, pass/fail and ADR on failure.

1. **Rauthy OIDC:** Auth Code+PKCE, verified callback, BFF sessions, logout/revoke, opt-in MFA/passkeys. **Advanced SSO:** prove per-tenant enterprise OIDC federation, issuer routing, safe subject mapping, logout and account linking. If unsupported, block module pending ADR; do not assert compatibility.
2. **Midtrans sandbox:** initiation, current notification signature secret/API server key behavior, amount/order validation, duplicate/out-of-order events, GET status reconciliation, refund evidence and secret separation.
3. **PostgreSQL RLS:** runtime role and FORCE RLS, SET LOCAL transaction safety, worker/pool isolation, tenant A/B and cross-tenant FK tests.
4. **PITR:** WAL continuity, offsite restore, Rauthy key restoration, object storage and total VPS failure, measured RPO/RTO.
5. **Module composition:** minimal/full/invalid graphs, no routes/jobs/menu/migrations for absent modules, no data deletion on disable.
6. **Caddy/custom domains:** ownership challenge, certificate issuance/renewal, host collision, unknown-host fail closed.

## Timing
Run Rauthy and Midtrans spikes **early**, before implementing dependent production features; RLS and composition tests begin with first slices; disaster recovery drill before production release. These spikes are implementation verification, not new product-discovery cycles.
