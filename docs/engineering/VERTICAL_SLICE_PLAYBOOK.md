# Mandatory vertical slice development playbook

**Never implement all backend modules before frontend.** The unit of delivery is a user journey, not a layer. Each slice should be small enough to review and demonstrate against a real database and API.

## Two-lane concurrent execution
**Contract/UI lane:** actor journey → wireframe/forms/table/filter states → field requirements → reviewed OpenAPI request/response/error/permission → generated TS client → React route and states. Contract-backed fixtures may support parallel progress.

**Data/backend lane:** DB schema + RLS + migration → Rust domain/application service → Axum route → outbox/jobs where relevant → integration tests.

**Join point:** regenerate client from approved contract, connect React to running API/DB, fix mismatches in the same slice, run E2E and cross-tenant tests, demo and merge. A frontend fixture is never the final data source.

## Sequencing example
Slice 0: repo skeleton, dev stack, CI, auth callback and typed API scaffolding, five portal shells.
Slice 1: login → account center → tenant switch → protected tenant shell.
Slice 2: tenant create/provision → tenant console form/status → admin listing.
Slice 3: invite/accept/revoke → both account and tenant UIs.
Slice 4: roles/permissions → forbidden and allowed journeys.
Slice 5: billing plan/invoice → tenant UI + admin UI; manual payment first, then Midtrans spike/integration.
Slice 6+: each Extended module as full UI/API/DB/test journey; don't batch all backend work first.

## Data accuracy loop
If UI needs a field, relation, filter, derived state, pagination or permission not in API: open a contract change, review it, update DB/service/client/UI/test together. Avoid arbitrary frontend joins or trusting client-calculated financial/authorization data.

## Agent handoff
For each slice: links to specs, OpenAPI diff, migrations, backend changes, frontend changes, tests, screenshots or reproducible demo instructions, unresolved risks, verification evidence.
