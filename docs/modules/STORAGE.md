# Storage — independent specification

## Scope and dependencies
S3 object metadata and signed URLs. Depends on Core (except Core itself).

## Entities and persistence
- `objects`: id, tenant_id, object_key, filename, content_type, size_bytes, checksum?, status, created_by, expires_at?

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | T/storage/objects | storage.read | Owner,Admin,Member | - | Object[] | Console / Files | Tenant scoped |
| POST | T/storage/uploads | storage.write | Owner,Admin | filename,content_type,size_bytes,checksum? | UploadGrant | Console / Upload | Reserve quota; signed PUT |
| POST | T/storage/objects/{id}/complete | storage.write | Owner,Admin | - | Object | Console / Upload | HEAD verify size/type/checksum when supported |
| POST | T/storage/objects/{id}/download | storage.read | Owner,Admin,Member | - | DownloadGrant | Console / Files | Ready only; short TTL |
| DELETE | T/storage/objects/{id} | storage.delete | Owner,Admin | - | Operation | Console / Files | Mark deleting then durable cleanup |

## Business rules and state transitions
Private bucket, random tenant-prefixed keys; no public ACL. Upload URL 10m, download 5m, default max 25 MiB configurable. Allowlist types; serve untrusted files as attachment. Pending upload expires after 24h; cleanup via core lifecycle executor or optional jobs. Verify actual object metadata; reject mismatches and release reservation. Separate staging credentials/buckets. Signed URL cannot be revoked instantly; short TTL bounds residual access.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **STORAGE-01:** Given the permitted actor and valid state, `GET T/storage/objects` satisfies: Tenant scoped. Verify response, persisted invariant and corresponding Console / Files state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **STORAGE-02:** Given the permitted actor and valid state, `POST T/storage/uploads` satisfies: Reserve quota; signed PUT. Verify response, persisted invariant and corresponding Console / Upload state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **STORAGE-03:** Given the permitted actor and valid state, `POST T/storage/objects/{id}/complete` satisfies: HEAD verify size/type/checksum when supported. Verify response, persisted invariant and corresponding Console / Upload state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **STORAGE-04:** Given the permitted actor and valid state, `POST T/storage/objects/{id}/download` satisfies: Ready only; short TTL. Verify response, persisted invariant and corresponding Console / Files state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **STORAGE-05:** Given the permitted actor and valid state, `DELETE T/storage/objects/{id}` satisfies: Mark deleting then durable cleanup. Verify response, persisted invariant and corresponding Console / Files state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
