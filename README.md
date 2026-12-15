# SaaS Starter Kit v1 — AI Agent Source of Truth

**Status:** Design Freeze v1.1 — expanded implementation baseline. **Implementation:** not yet verified. **Development model:** mandatory hybrid vertical slices (backend + frontend + DB + contract + tests in parallel). This repository is a specification package, not an implemented application.

Slice 0 scaffolding includes a local development stack, frontend portal shells and operational probes. It is not a complete application or an accepted slice; see [implementation progress](docs/engineering/PROGRESS.md) for current evidence and remaining work.

The operational OpenAPI contract and generated TypeScript client are available in [contracts/openapi/slice-0.yaml](contracts/openapi/slice-0.yaml) and [packages/api-client](packages/api-client/README.md). They do not yet include functional account, tenant or login operations.

## Reading order
1. `AGENTS.md` (non-negotiable agent behavior)
2. `docs/product/PRODUCT_SPEC.md` and `BUSINESS_RULES.md`
3. `docs/architecture/SYSTEM_ARCHITECTURE.md`, `MODULE_GRAPH.md`, `SECURITY.md`
4. `docs/contracts/API_CONTRACT.md`, `DATA_CONTRACT.md`, `STATE_MACHINES.md`, `EVENTS_AND_JOBS.md`
5. Relevant `docs/modules/*.md` and portal specification
6. `docs/engineering/VERTICAL_SLICE_PLAYBOOK.md`, `QUALITY_GATES.md`, `DEFINITION_OF_DONE.md`
7. Operations, ADRs, verification register

## Contract authority
Approved ADR > approved business rules > API/data contracts > architecture/security standards > feature specifications > implementation tasks. An agent **must not invent business rules** or silently resolve contradictions. Raise a decision request for genuinely product-affecting uncertainty; make local reversible implementation choices within approved constraints.

## Scope and limitations
A generic independent SaaS product template; tenant = organization/workspace within one product. The template is not a centralized multi-product SaaS control plane. Extended modules must be fully implemented in v1, but optionally composable. New logical ERD and execution roadmap are included; reconcile external originals if later supplied. Do not assert a technical spike has passed before evidence exists.

## Documentation index
- Product: PRODUCT_SPEC, BUSINESS_RULES, FEATURE_CATALOG, PORTALS
- Architecture: SYSTEM_ARCHITECTURE, MODULE_GRAPH, SECURITY, AUTH_IDENTITY, TENANCY_RLS, FRONTEND_ARCHITECTURE, REPOSITORY_LAYOUT
- Contracts: API_CONTRACT, DATA_CONTRACT, STATE_MACHINES, EVENTS_AND_JOBS, AUTHORIZATION_MATRIX
- Modules: CORE and ten independent Extended module specifications
- Engineering: VERTICAL_SLICE_PLAYBOOK, AI_AGENT_WORKFLOW, DEFINITION_OF_DONE, QUALITY_GATES, ACCEPTANCE_JOURNEYS
- Operations: DEPLOYMENT, OBSERVABILITY, BACKUP_RECOVERY, TECHNICAL_SPIKES
- Decisions: ADR_REGISTER, VERIFICATION_REGISTER
- Templates: SLICE_TEMPLATE, ADR_TEMPLATE

## Revision 1.1 entry points

- [Independent module specs](docs/modules/)
- [Operation catalog](docs/contracts/OPERATION_CATALOG.md), [data dictionary](docs/contracts/DATA_DICTIONARY.md), [ERD](docs/contracts/ERD.md), [event catalog](docs/contracts/EVENT_CATALOG.md)
- [Page inventory](docs/product/PAGE_INVENTORY.md), [test matrix](docs/engineering/TEST_MATRIX.md), [traceability](docs/engineering/TRACEABILITY_MATRIX.md)
- [Execution roadmap](docs/engineering/IMPLEMENTATION_ROADMAP.md), [configuration](docs/operations/CONFIGURATION_REGISTRY.md), [runbooks](docs/operations/RUNBOOKS.md), [template setup](docs/operations/LOCAL_AND_TEMPLATE_SETUP.md)
- [Delegated defaults and limitations](docs/decisions/REVISION_DECISIONS.md)

Concrete executable OpenAPI schemas and SQL migrations are mandatory reviewed slice deliverables, not supplied application code. The operation catalog is the binding logical contract. Technical spikes remain unexecuted.
