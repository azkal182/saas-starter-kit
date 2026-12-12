# Requirement traceability

| Requirement | Specification | Verification |
|---|---|---|
| CORE — Mandatory identity, tenancy, membership, RBAC, audit and configuration | ../modules/CORE.md | TEST_MATRIX.md (CORE IDs) |
| BILLING — Plans, subscriptions, invoices, payment and refunds | ../modules/BILLING.md | TEST_MATRIX.md (BILLING IDs) |
| ENTITLEMENTS — Feature grants and quotas | ../modules/ENTITLEMENTS.md | TEST_MATRIX.md (ENTITLEMENTS IDs) |
| USAGE_METERING — Idempotent usage ingestion and aggregates | ../modules/USAGE_METERING.md | TEST_MATRIX.md (USAGE_METERING IDs) |
| NOTIFICATIONS — SMTP delivery and templates | ../modules/NOTIFICATIONS.md | TEST_MATRIX.md (NOTIFICATIONS IDs) |
| STORAGE — S3 object metadata and signed URLs | ../modules/STORAGE.md | TEST_MATRIX.md (STORAGE IDs) |
| WEBHOOKS — Signed outgoing event delivery | ../modules/WEBHOOKS.md | TEST_MATRIX.md (WEBHOOKS IDs) |
| API_KEYS — Scoped machine principals | ../modules/API_KEYS.md | TEST_MATRIX.md (API_KEYS IDs) |
| FEATURE_FLAGS — Global and tenant feature availability | ../modules/FEATURE_FLAGS.md | TEST_MATRIX.md (FEATURE_FLAGS IDs) |
| BACKGROUND_JOBS — Optional general-purpose durable jobs | ../modules/BACKGROUND_JOBS.md | TEST_MATRIX.md (BACKGROUND_JOBS IDs) |
| ADVANCED_SSO — Enterprise OIDC federation through Rauthy | ../modules/ADVANCED_SSO.md | TEST_MATRIX.md (ADVANCED_SSO IDs) |
| Five portals | ../product/PAGE_INVENTORY.md | Acceptance journeys |
| Hybrid vertical slices | VERTICAL_SLICE_PLAYBOOK.md | Definition of Done |
| RLS and security | ../architecture/TENANCY_RLS.md | Cross-tenant negative tests |
| Deployment and DR | ../operations/RUNBOOKS.md | Staging and restore drill |
| Independent products | ../operations/LOCAL_AND_TEMPLATE_SETUP.md | Minimal/full composition |
| External integrations | ../operations/TECHNICAL_SPIKES.md | Recorded spike evidence |
