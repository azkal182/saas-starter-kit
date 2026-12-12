# Identity and sessions

Rauthy primary Rust OIDC IdP, own logical PostgreSQL database. Core SaaS owns global users, external identity links `(issuer, subject)` unique, tenants, memberships, roles, authorization. Never auto-link by email alone. Enterprise tenant federation only if technical spike validates Rauthy capability and tenant mapping; otherwise block Advanced SSO pending ADR, do not silently introduce second auth system.

Flow: authorization code + PKCE → validated OIDC callback → resolve/create internal global user under signup policy → BFF opaque revocable session → tenant switch checks membership each request → logout/revoke clears server-side session. Email verification before activation. Optional MFA/passkeys for every actor; reauth for owner transfer/deletion/security changes.

Session defaults: 30m inactivity, 7d absolute, both configurable. Tokens remain server-side. Revocation must invalidate tenant access on next request; cache invalidation must not permit stale authorization. Session IDs rotated at privilege transitions; tenant switching never trusts an unverified header.

Account deletion is controlled: verify all memberships/ownerships and applicable retention; unlink/erase personal identifiers where permissible; preserve legally required financial/audit referential integrity with privacy-aware redaction.
