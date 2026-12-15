# Decision register — Design Freeze v1

| ID | Decision | Status |
|---|---|---|
| ADR-001 | Independent SaaS products, tenant workspace within product | Approved |
| ADR-002 | Rust Axum modular monolith, PostgreSQL shared-schema RLS | Approved |
| ADR-003 | Rauthy primary OIDC, internal user mapping, no email-only link | Approved, compatibility gate |
| ADR-004 | BFF opaque server-side sessions, MFA/passkeys opt-in | Approved |
| ADR-005 | Five React logical portals, one initial frontend image | Approved |
| ADR-006 | All Extended modules fully functional but optional | Approved |
| ADR-007 | Static module composition + dependency validation | Approved |
| ADR-008 | OpenAPI contract-first + generated TS client | Approved |
| ADR-009 | Vertical slices backend/frontend/DB/tests together | Approved, mandatory |
| ADR-010 | Billing per tenant, invoice full settlement, Midtrans/manual | Approved, sandbox gate |
| ADR-011 | PostgreSQL outbox/jobs, no required Redis/NATS | Approved |
| ADR-012 | Single VPS isolated Compose staging/prod + Caddy/GHCR | Approved |
| ADR-013 | PITR objectives RPO 15m/RTO 4h | Approved targets, drill pending |
| ADR-014 | Tenant deletion 30d, controlled account deletion | Approved |
| ADR-015 | Invoice immutable, cursor pagination, versioned events | Approved baseline |
| ADR-016 | Midtrans sandbox refund verification gate | Proposed, provider verification blocked |

ADRs here are a decision index, not evidence of completed implementation. New ADRs only for genuine deviations, not every local coding choice.
