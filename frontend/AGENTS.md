# Frontend agent instructions

Root `AGENTS.md` and `docs/architecture/FRONTEND_ARCHITECTURE.md` remain authoritative.

- **Locked stack:** React 19 + TypeScript strict, Vite, Tailwind CSS v4, `shadcn/ui` (Radix UI) in `packages/ui` + selective free/open-source `@reui` registry extensions on demand (never Pro/licensed items), TanStack Router (`@tanstack/router-plugin` with `autoCodeSplitting`), TanStack Query (tenant-scoped query keys), TanStack Table, React Hook Form + Zod, ESLint (`jsx-a11y`), Prettier, Vitest, Playwright, and `@saas/api-client` (generated client only).
- **Official CLI-first UI rule:** When adding any UI component available via the official `shadcn` CLI (standard `shadcn/ui` or free `@reui` registry), you MUST install it using the official CLI into `packages/ui`. Do not hand-author generic UI components that exist in the official CLI/registry; only build custom components when the requirement is genuinely custom or domain-specific.
- **Delivery:** Build portal UI and data needs early in parallel with backend contracts, mark temporary fixtures explicitly, and verify against real API + PostgreSQL with Playwright. Follow the vertical slice playbook and Definition of Done.
