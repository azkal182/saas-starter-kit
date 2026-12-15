# Shared UI Package (`@saas/ui`)

Shared UI primitives for all five SaaS Starter Kit portals.

## Component sourcing rule
- **Primary base:** `shadcn/ui` (Radix UI primitives)
- **Selective extensions:** free/open-source `@reui` registry items (configured in `components.json`) on demand — never paid/Pro items or `REUI_LICENSE_KEY`.
- **Mandatory CLI usage:** Install standard `shadcn/ui` or free `@reui` components using the official CLI from `packages/ui`:

```sh
cd packages/ui
pnpm dlx shadcn@latest add button badge card alert
pnpm dlx shadcn@latest add @reui/data-grid   # example on-demand free ReUI block
```

Re-export installed components from `src/index.ts`.
