# System architecture

Modular monolith Rust/Axum/Tokio/SQLx, PostgreSQL shared schema, external Rauthy IdP with separate logical DB, React/Vite/TypeScript portals in one frontend image, BFF opaque sessions, PostgreSQL outbox/jobs, external S3-compatible storage, Caddy TLS edge. Single VPS Docker Compose with isolated staging and production stacks. No Redis/Kafka/NATS requirement.

## Boundaries
HTTP routes → application services → domain → repositories; domain independent of transport/SQLx. Modules own tables, migrations, permissions, events. Cross-module operations through public application interfaces and durable events; no foreign module table writes. Transactions live at application service boundaries. Platform and tenant operations have separate policy enforcement.

## Request path
Caddy validates host/routing → frontend/BFF → server-side session/OIDC validation → resolve tenant from verified host or route → membership + role + permission + entitlement + feature/module checks → transaction with RLS tenant context → response. Unknown hostname fail closed. Background workers establish explicit tenant context per job.

## Eventual consistency
Outbox commit atomically with business transaction; worker claims and delivers at least once. Idempotent consumers, retry, dead letter, correlation IDs. No assumption of exactly-once delivery.

## Availability constraints
Single VPS is shared failure domain; staging resource limits. RPO/RTO are targets verified by recovery exercise, not infrastructure guarantees.
