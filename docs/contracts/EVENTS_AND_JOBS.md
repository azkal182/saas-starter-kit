# Events, outbox, background jobs

Event envelope: `event_id`, `event_type`, `schema_version`, `occurred_at`, `correlation_id`, optional tenant_id (mandatory for tenant events), causation_id where useful, typed payload. Additive optional fields compatible; breaking changes versioned; consumers support supported versions and idempotent deduplication.

Business write and outbox insert commit in same transaction. Dispatcher claims with locking, retries with exponential backoff/jitter, records delivery and dead-letter. At-least-once, no exactly-once assumption. Avoid secret/PII in payload. Use bounded batch size and observable backlog.

Job contract: type, payload schema/version, tenant context, unique/idempotency key, run_at, attempts/max attempts, lease owner/expiry, heartbeat, status, last error, correlation ID. Reclaim expired leases; retry only safe operations. Module declares dependency on Background Jobs if durable execution required; invalid composition fails startup.

Notifications default 5 retries; outgoing webhooks 10 attempts within 24h then dead-letter. Do not treat these as universal limits for all job classes. Each module defines its own schedule and recovery semantics.
