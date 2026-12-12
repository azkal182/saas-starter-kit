# Operational runbooks

## Release
Build immutable digest, scan, backup checkpoint, migrate staging, smoke login/tenant/payment test, approve production, migrate once, deploy digest, verify readiness and error rates. Roll back digest only if schema compatible; otherwise forward fix.

## Total VPS loss
Declare incident, record last archived WAL timestamp, provision replacement host, restore encrypted secrets/IdP keys and both databases from base backup + WAL to consistent recovery target, restore object metadata and verify objects, deploy pinned digest, test login and tenant isolation, switch DNS, measure actual RPO/RTO. Never overwrite only surviving backup.

## Payment incident
Pause settlement worker if integrity risk, preserve callbacks, reconcile authoritative provider status, review exceptions with authorized actor, resume idempotently; no manual DB edits.

## Tenant isolation incident
Disable affected operation, preserve audit, revoke impacted sessions/keys, assess scope, patch and run negative tests, follow applicable notification obligations.

## Domain/TLS failure
Disable unverified route, check DNS challenge and certificate logs, renew only verified hostname, retain safe default domain.

## Queue failure
Inspect lease/attempts/dead letters, fix dependency, replay only idempotent handlers, verify no duplicate side effects.

## Backup failure
Alert on WAL archive lag approaching 15m, check credentials/storage, restore drill before declaring healthy; daily backup success alone is insufficient.
