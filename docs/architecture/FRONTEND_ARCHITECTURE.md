# Frontend architecture

React 19 + TypeScript strict, Vite, Tailwind CSS v4, shadcn/ui (Radix UI primitives) in `packages/ui` with selective free/open-source `@reui` registry extensions on demand, TanStack Router with `@tanstack/router-plugin` (file-based route generation and automatic code splitting), TanStack Query, TanStack Table, React Hook Form + Zod, ESLint (`jsx-a11y`), Prettier (`prettier-plugin-tailwindcss`), Vitest, Playwright, and pnpm workspace (plus Turborepo as shared packages scale). Five logical portals deployed initially through one frontend image. Shared packages: `ui`, generated `api-client`, `auth`, `permissions`, `config`. Marketing SEO prerender. Route guards are presentation only; backend owns authorization.

## UI component sourcing rule
- **Primary base:** `shadcn/ui` on the Radix UI primitive ecosystem inside `packages/ui`. Keep a single primitive ecosystem (Radix UI) across all portals; do not mix Radix UI and Base UI primitives.
- **Selective extensions:** `@reui` registry may be configured in `packages/ui/components.json` for complex components not covered by standard `shadcn/ui` (for example `data-grid`, `filters`, `file-upload`, `stepper`) on demand in the slice that needs them. **Only free/open-source registry items are permitted**; never add paid/Pro items or require a `REUI_LICENSE_KEY`.
- **Official CLI mandatory:** Whenever a needed UI component is available through the official `shadcn` CLI (standard `shadcn/ui` or free `@reui` registry), install it via the official CLI into `packages/ui`. Do **not** hand-build duplicate generic UI components from scratch. Hand-authored components are allowed only for domain-specific, portal-specific, or genuinely custom components not available via the official CLI.

## Vertical slice rule
Start page/routes, UI states and data needs in the same iteration as API design. Produce typed client from reviewed OpenAPI, not hand-maintained incompatible fetch shapes. Frontend may use contract-backed temporary fixtures during parallel work, but the slice is not done until connected to real API + PostgreSQL and E2E tested. Every mutation has pending/success/error UX; every list handles empty/filtered/paginated states. Cache keys include tenant identity and authorization-sensitive scope; clear tenant caches on switch/logout/revocation.

## UX states
Unauthorized vs forbidden vs feature-not-enabled vs subscription-restricted must be distinct. Suspended tenant recovery console remains accessible only to approved operations. Modules absent at compile time do not register menu/routes. Accessible forms, keyboard interaction, loading and retry states required.
