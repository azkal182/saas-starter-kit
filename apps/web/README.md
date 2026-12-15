# Frontend Web App (`@saas/web`) — Slice 0 Five-Portal Shell

React + TypeScript (strict) + Vite + Tailwind CSS + TanStack Router + TanStack Query + React Hook Form + Zod frontend implementing the Slice 0 five-portal shell:

1. **Marketing**: `/`, `/features`, `/pricing` (Billing-gated), `/faq`, `/signup` (signup-gated)
2. **Auth / Account Center**: `/login`, `/callback` (live Slice 0 fail-closed probe), `/logout`, `/account/*`
3. **SaaS Admin**: `/admin/*` (platform administration only, not a VPS console)
4. **Tenant Console**: `/console/*` (workspace settings, members, roles, domains, recovery, and module-gated screens)
5. **Tenant Application**: `/app` (generic workspace shell and empty dashboard; no invented product domain)

## Generated API client & contract drift checks

The app consumes `@saas/api-client` (`packages/api-client`) with same-origin requests (`credentials: "same-origin"`) and stores no access or refresh tokens in `localStorage`.

Live Slice 0 endpoints currently integrated:
- `GET /health/live`
- `GET /health/database` (including live `503` RFC 9457 Problem Details + UUIDv7 `correlation_id`)
- `GET /api/v1/auth/callback` (live fail-closed `400`/`503` RFC 9457 Problem Details + UUIDv7 `correlation_id`)

All other portal screens render explicit **Temporary Fixture — Not Integrated** notices until their vertical slices land.

## Commands (from repository root)

```sh
make dev                  # start API, local services, and Vite together
pnpm web:check             # api:check (drift) + api:test + typecheck + eslint + vitest + vite build
pnpm web:dev               # local dev server (proxies /health and /api to 127.0.0.1:${API_PORT:-3000})
make test-frontend-smoke   # Playwright smoke tests against real local Rust API + disposable PostgreSQL
make test-dev-stack        # smoke the integrated make dev entry point with disposable services
```
