# Observability and audit

Structured JSON logs with request_id, trace_id, tenant_id where safe, module, operation, outcome and duration; redact tokens, API keys, payment secrets and personal data. Metrics: HTTP errors/latency, DB pool, queue depth/oldest age, job retries/dead letters, webhook/notification failures, payment reconciliation lag, RLS/security denials, backups and disk space. OpenTelemetry tracing with sampling and safe attributes. Lightweight deployment: avoid mandatory heavyweight monitoring stack on single VPS.

Alerts for API outage, elevated error rate, job backlog, payment callback/reconciliation failures, TLS expiry, backup/WAL failure, disk pressure, restore drill failure. Define severity and runbook owner. Operational audit default 365d, legal/financial exceptions; immutable enough to support investigations and privacy-aware retention.
