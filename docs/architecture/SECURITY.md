# Security and threat model

## Trust boundaries
Internet → Caddy → BFF/API → PostgreSQL; OIDC redirect boundary; payment webhook boundary; S3 signed URL boundary; background workers. Client tenant IDs, feature flags, roles, prices and payment statuses are never authoritative.

## Controls
Secure HttpOnly SameSite cookies, CSRF on state-changing BFF requests, session rotation/revocation, 30m idle/7d absolute configurable. Tokens held server-side. Login OIDC Authorization Code + PKCE, validate issuer/audience/state/nonce, callback allowlist. Reauthentication for sensitive actions, optional MFA/Passkeys for all actors. Rate limits per IP/user/tenant/key/endpoint; secrets redacted from logs.

Authorization default deny at platform/tenant/resource layers; permission + entitlement + module/flag gates. Platform Admin no tenant data bypass. DB roles split runtime/migration/maintenance, no runtime BYPASSRLS, FORCE RLS where appropriate; tenant-scoped composite foreign keys and negative tests. Unknown host fail closed.

API keys hashed, scoped, expiring, rotated, shown once. Webhook HMAC verification, replay resistance, idempotency. Midtrans notification signature secret distinct from API server key when merchant config requires it; check actual provider docs/config at integration. Audit actor, tenant, action, object, timestamp, correlation ID; no secrets or unnecessary personal data.

## Abuse tests
IDOR, cross-tenant access, forged tenant context, revoked membership, owner transfer, CSRF, replayed provider callbacks, stale events, double payment, unsafe signed URLs, privilege escalation, tenant-host collision, worker RLS leakage.
