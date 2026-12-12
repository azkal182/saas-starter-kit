# Backup and disaster recovery

Targets **RPO <=15 minutes**, **RTO <=4 hours**. These are objectives, not proven guarantees. PostgreSQL physical base backups + WAL archiving for PITR; encrypted offsite storage, verify WAL continuity and backup completeness. Defaults: PITR 7 days, daily backups 30 days, monthly archives 3 months; adjust for storage capacity and legal/financial requirements. Protect Rauthy DB, IdP encryption/signing keys, application secrets/config, Caddy/domain state, and external S3 objects (versioning/replication as appropriate). Staging/prod isolated.

## Restore drill
Simulate total VPS loss; provision replacement host, restore config/secrets/keys, DB to chosen timestamp, Rauthy, object metadata/files, TLS/routing, worker queues, run integrity tests and traffic smoke. Measure actual last durable transaction vs incident (RPO) and incident-to-service (RTO). Record evidence, failures and follow-up actions. Shared-schema PITR restores whole DB; do not promise tenant-specific rollback without separate proven procedure.

## Tenant deletion interaction
30-day application recovery window is distinct from backup retention. Purged tenant data may persist in encrypted backups until rotation; define legal hold and access policy, do not claim instant erasure from immutable backups.
