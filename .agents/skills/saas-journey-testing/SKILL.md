---
name: saas-journey-testing
description: Design and verify SaaS starter kit acceptance journeys with appropriate API, PostgreSQL, UI and Playwright tests, including relevant negative and isolation cases.
---

# Acceptance journey testing

Read the relevant IDs in `docs/engineering/TEST_MATRIX.md`, `ACCEPTANCE_JOURNEYS.md`, module spec and `DEFINITION_OF_DONE.md`. Map each journey to its actor, fixture, tenant, permission, expected API and UI states, database invariant and audit event where applicable. Test behavior and meaningful failure modes, not merely implementation structure.

Choose checks appropriate to the slice: domain tests, real PostgreSQL integration and migration checks, API/contract checks, UI states and a Playwright journey against the running API and database. Cover unauthorized/forbidden and cross-tenant cases when relevant; add concurrency, idempotency, worker reuse or provider cases when the operation calls for them. Fixture-backed UI work is not proof of integrated completion.

Discover actual commands and environment prerequisites. Run relevant available checks and record exact results; distinguish failures, unavailable dependencies and unrun checks. Do not report compile or mocked tests as a passed real-service E2E. Update `docs/engineering/PROGRESS.md` when verification evidence changes without overwriting unrelated history.
