---
name: saas-contract-client
description: Draft or change the SaaS starter kit OpenAPI contract and keep the Rust API and generated TypeScript client aligned within a vertical slice.
---

# Contract and generated client

Read `docs/contracts/API_CONTRACT.md`, the relevant operation catalog entries, module spec, authorization matrix, page inventory and acceptance IDs. The catalog is logical, not an existing executable schema. Define and review a concrete OpenAPI diff before coding, including relevant tenant and host scope, authentication, permissions/entitlements, typed payloads, examples and errors. Apply the repository's Problem Details, pagination, idempotency and concurrency conventions when applicable; flag breaking changes and unresolved business-rule conflicts.

Create or update the executable contract and generator pipeline if missing. Name OpenAPI contract files, schemas, `operationId`s, and client helpers after their **domain/technical module** (e.g., `core.yaml`, `billing.yaml`, `getAccountProfile`), NEVER after a slice number (never `slice-1.yaml` or `slice1Login`). Discover actual repo commands rather than assuming they exist. Generate the TypeScript client from the reviewed contract; do not hand-edit generated output. Implement and connect the server and UI against that contract, revising all affected parts if UI data needs expose a mismatch. Run available contract validation, client regeneration/diff and implementation checks; report commands and results or explicitly identify missing verification. Update progress when implementation or evidence changes.
