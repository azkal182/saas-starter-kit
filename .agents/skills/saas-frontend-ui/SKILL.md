---
name: saas-frontend-ui
description: Build and maintain SaaS starter kit frontend routes, shared UI components in packages/ui, and portal views following the locked React/Tailwind/shadcn/ReUI/TanStack stack and official CLI component sourcing rule.
---

# SaaS frontend UI and component sourcing

Read `frontend/AGENTS.md`, `docs/architecture/FRONTEND_ARCHITECTURE.md`, `docs/product/PORTALS.md`, and `docs/product/PAGE_INVENTORY.md` before changing frontend UI or shared components.

## Locked frontend stack
- **Framework & styling:** React 19, TypeScript strict, Vite, Tailwind CSS v4, Prettier (`prettier-plugin-tailwindcss`), ESLint (`jsx-a11y`).
- **UI library:** `shadcn/ui` (Radix UI primitive ecosystem) in `packages/ui` (`@saas/ui`) as the primary base, plus selective **free/open-source** `@reui` registry components on demand (for example `data-grid`, `filters`, `file-upload`, `stepper`). Never add paid/Pro ReUI blocks or require a `REUI_LICENSE_KEY`. Never mix Radix UI and Base UI primitives.
- **Routing, data & forms:** TanStack Router with `@tanstack/router-plugin` (file-based routes + `autoCodeSplitting: true`), TanStack Query with tenant-scoped query keys, TanStack Table, React Hook Form + Zod, and `@saas/api-client` (generated client only; no hand-maintained fetch shapes or `localStorage` tokens).

## Mandatory official CLI rule for UI components
- Whenever a needed UI component is available through the official `shadcn` CLI (standard `shadcn/ui` or free `@reui` registry configured in `packages/ui/components.json`), you **MUST** add it using the official CLI (`pnpm --filter @saas/ui exec shadcn add <component>` or `pnpm dlx shadcn@latest add ...` from `packages/ui`).
- Do **NOT** hand-build duplicate generic UI components (such as buttons, cards, badges, dialogs, alerts, dropdowns, tabs, inputs, sheets, data grids) from scratch when they exist in the official CLI/registry.
- Hand-authored components are permitted **only** for genuinely custom, portal-specific, or domain-specific compositions (for example `PortalShell`, `OperationalStatusCard`, `ScreenShellView`, or custom domain widgets) built on top of `@saas/ui` primitives.

## Naming rule (technical & domain only)
- Name all frontend files, folders, route files, test files, hooks, components, functions, and variables after their **technical responsibility or domain concept** (for example `auth-session.spec.ts`, `useOperationalHealth`, `AccountProfilePage`), NEVER after a slice number (never `slice1-auth.spec.ts`, `Slice1LoginCard`, `slice1Enabled`). Slice numbers belong only in `targetSlice` fixture notices and `PROGRESS.md`.

## Verification
Before finishing a frontend change, run `pnpm web:check` (contract/client drift check, API client test, Prettier format check, TypeScript strict check, ESLint, Vitest, Vite build), `pnpm audit --audit-level high`, and the applicable Playwright test against the real local API and PostgreSQL (`make test-frontend-smoke`). Update `docs/engineering/PROGRESS.md` with actual evidence.
