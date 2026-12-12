# Logical data dictionary

This is the binding logical schema; SQL migrations and exact DTOs are authored per slice. Every `id` and `*_id` is UUIDv7 (foreign keys reference owning entity), timestamps (`*_at`, `*_until`, period/window boundaries) are UTC timestamptz, `*_minor`, quota, quantity and size_bytes are bigint with nonnegative checks except signed adjustments; versions/attempts are integer; `*_json` is validated JSONB; status/kind/provider are constrained text enums; enabled/protected/cancel_at_period_end/emergency_disabled/default_enabled are boolean; other fields are bounded text. `?` nullable, otherwise NOT NULL. All owned tables include created_at and updated_at except append-only events/audit. Tenant-owned FK uses (tenant_id,id), indexed tenant_id first. Global tables use explicit platform policy, nullable tenant_id tables require separate global and tenant policies. Secrets encrypted or hashed as specified, never returned. Default text limit 255, body/metadata bounded 64KiB, URL 2048. Unique constraints and transition checks enforced transactionally. No cross-module writes.

## CORE

- `users`: id, display_name, email, status, deleted_at?
- `identities`: id, user_id, issuer, subject; unique issuer+subject
- `sessions`: id, user_id, token_hash, encrypted_tokens, last_seen_at, expires_at, revoked_at?
- `tenants`: id, slug, name, status, previous_status?, deletion_due_at?, branding_json, version
- `memberships`: id, tenant_id, user_id, status, version; unique tenant+user
- `invitations`: id, tenant_id, email, token_hash, role_id, expires_at, status
- `roles`: id, tenant_id, name, protected; role_permissions: tenant_id, role_id, permission_key
- `membership_roles`: tenant_id, membership_id, role_id
- `domains`: id, tenant_id, hostname, status, challenge_hash, verified_at?; global hostname unique
- `lifecycle_steps`: id, tenant_id, workflow_id, step, status, attempts, lease_until?
- `audit_entries`: id, tenant_id?, actor_id?, action, target_id?, correlation_id, metadata_json
- `settings`: id, tenant_id?, key, value_json, version

## BILLING

- `plans`: id, code, name, status
- `plan_versions`: id, plan_id, version, currency, monthly_amount_minor, yearly_amount_minor, published_at
- `subscriptions`: id, tenant_id, plan_version_id, status, period_start, period_end, cancel_at_period_end, next_plan_version_id?, grace_until?
- `invoices`: id, tenant_id, subscription_id, number?, status, currency, amount_minor, period_start, period_end, due_at, snapshot_json
- `payment_attempts`: id, tenant_id, invoice_id, provider, provider_ref?, status, amount_minor, currency, raw_status?, verified_at?
- `refunds`: id, tenant_id, payment_attempt_id, amount_minor, status, provider_ref?, reason
- `adjustments`: id, tenant_id, invoice_id, amount_minor, reason, created_by
- `payment_exceptions`: id, tenant_id, attempt_id, reason, status

## ENTITLEMENTS

- `features`: id, key, name, kind, unit?
- `plan_grants`: id, plan_version_id, feature_id, enabled, quota?
- `tenant_grants`: id, tenant_id, feature_id, enabled, quota?, expires_at?, reason

## USAGE_METERING

- `metrics`: id, key, unit, aggregation
- `usage_events`: id, tenant_id, metric_id, source_event_id, quantity, occurred_at, ingested_at; unique tenant+metric+source_event_id
- `usage_aggregates`: id, tenant_id, metric_id, window_start, window_end, quantity

## NOTIFICATIONS

- `notification_templates`: id, tenant_id?, key, version, subject, body, variables_json
- `notification_deliveries`: id, tenant_id?, template_id, recipient, status, attempts, next_attempt_at?, last_error?

## STORAGE

- `objects`: id, tenant_id, object_key, filename, content_type, size_bytes, checksum?, status, created_by, expires_at?

## WEBHOOKS

- `webhook_endpoints`: id, tenant_id, url, encrypted_secret, status, event_types_json
- `webhook_deliveries`: id, tenant_id, endpoint_id, event_id, status, attempts, next_attempt_at?, response_code?, last_error?

## API_KEYS

- `api_keys`: id, tenant_id, issuer_user_id, name, prefix, secret_hash, scopes_json, expires_at, revoked_at?, last_used_at?

## FEATURE_FLAGS

- `flags`: id, key, default_enabled, emergency_disabled, version
- `flag_overrides`: id, tenant_id, flag_id, enabled, version

## BACKGROUND_JOBS

- `jobs`: id, tenant_id?, kind, payload_json, status, attempts, max_attempts, run_at, lease_until?, lease_token?, last_error?, dedupe_key?

## ADVANCED_SSO

- `sso_connections`: id, tenant_id, issuer, client_id, encrypted_client_secret, status, verified_at?, provider_ref?
- `sso_identity_links`: id, tenant_id, user_id, issuer, subject; unique tenant+issuer+subject

## Foundation records
- outbox_events: id, tenant_id?, event_type, schema_version, payload_json, correlation_id, occurred_at, status, attempts, next_attempt_at?
- consumer_receipts: consumer_key, event_id, processed_at; unique pair
- idempotency_records: principal_key, tenant_id?, operation_key, request_hash, response_json, expires_at; unique principal/scope/key
- rate_limit_buckets: scope_key, window_start, count; atomic increment, bounded expiry
- account_deletion_requests: id, user_id, status, requested_at, completed_at?
- platform_roles and platform_role_permissions: explicit separate platform scope; never tenant wildcard.
