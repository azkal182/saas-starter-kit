# Frontend architecture

React + TypeScript strict, Vite, Tailwind/shadcn, TanStack Router + Query, React Hook Form/Zod, pnpm/Turborepo. Five logical portals deployed initially through one frontend image. Shared packages: ui, generated api-client, auth, permissions, config. Marketing SEO prerender. Route guards are presentation only; backend owns authorization.

## Vertical slice rule
Start page/routes, UI states and data needs in the same iteration as API design. Produce typed client from reviewed OpenAPI, not hand-maintained incompatible fetch shapes. Frontend may use contract-backed temporary fixtures during parallel work, but the slice is not done until connected to real API + PostgreSQL and E2E tested. Every mutation has pending/success/error UX; every list handles empty/filtered/paginated states. Cache keys include tenant identity and authorization-sensitive scope; clear tenant caches on switch/logout/revocation.

## UX states
Unauthorized vs forbidden vs feature-not-enabled vs subscription-restricted must be distinct. Suspended tenant recovery console remains accessible only to approved operations. Modules absent at compile time do not register menu/routes. Accessible forms, keyboard interaction, loading and retry states required.
