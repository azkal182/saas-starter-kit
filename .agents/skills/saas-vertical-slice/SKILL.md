---
name: saas-vertical-slice
description: Plan and implement a user-facing SaaS starter kit feature as an integrated vertical slice, from reviewed contract through UI and real-service verification.
---

# SaaS vertical slice

Read README, root and relevant scoped AGENTS.md, the applicable independent module spec, operation catalog, data dictionary, page inventory, acceptance IDs, delegated defaults and relevant ADRs. Use the implementation roadmap for slice ordering and the vertical slice playbook for execution; do not treat its illustrative numbering as a replacement roadmap.

Identify the journey, actor, tenant/host scope, data ownership, permission, entitlement, module and flag gates, UI states, failures and acceptance criteria. Draft and review the concrete OpenAPI diff before implementation. Start UI layout and API data needs as soon as the contract can be designed; develop frontend and backend within the same slice. Resolve contract mismatches in the contract, service, generated client and UI together. Fixtures may support development, but are not the finished integration.

Implement applicable module-owned migration/RLS, service, generated client, route and UI states, audit/observability and tests. **Strict naming rule:** all technical files, folders, OpenAPI files, migrations, test files, functions, types, and variables MUST be named after their technical or domain purpose (e.g., `auth.rs`, `core.yaml`, `auth-session.spec.ts`), NEVER after a slice number (never `slice1.rs`, `slice-1.yaml`, `slice1Status`). For frontend UI work, follow `docs/architecture/FRONTEND_ARCHITECTURE.md` and `saas-frontend-ui`: use `@saas/ui` (`shadcn/ui` on Radix UI + selective free `@reui` registry only), `@tanstack/router-plugin` file-based routes with auto code-splitting, and ALWAYS install available UI components via the official `shadcn` CLI rather than hand-building them (only build custom components when genuinely custom or domain-specific). Join against the real API and PostgreSQL and run the applicable integration and Playwright journey. Follow the Definition of Done and record actual evidence and unresolved blockers in `docs/engineering/PROGRESS.md`. Slice 0 establishes the scaffolding and smoke gate; it must not claim later journeys or provider spikes passed. Do not invent business decisions; follow the repo's escalation rules.
