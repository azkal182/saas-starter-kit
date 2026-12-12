# AI coding agent orchestration

## Roles (may be one agent or multiple)
Planner/architect ensures approved contracts and ADR compliance; API/data agent drafts reviewed schema and migrations; backend agent implements Rust service; frontend agent builds React UI in parallel; QA/security agent writes negative/E2E tests; integrator reconciles contract/client and merges. Multiple agents must not concurrently edit generated client or same migration without coordination.

## Task protocol
Each task includes slice ID, user journey, acceptance criteria, source contracts, permission/tenant scope, UI states, API diff, DB changes, tests, explicit exclusions. Create small branches/PRs. First establish shared OpenAPI and fixture examples; work in parallel; integrate early; merge only after real API E2E passes.

## Decision discipline
No silent business-rule changes. Use ADR for approved architecture deviation; issue blocker for missing external capability. Local reversible implementation decisions are allowed when consistent with contracts, but document them. Do not call a feature complete when only backend exists or UI uses mocked data.

## Change control
Review OpenAPI breaking changes, data migrations, module dependency changes, RLS policy changes and money logic with extra scrutiny. Maintain a decision log, not a new endless gap questionnaire.
