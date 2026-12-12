# Verification and assumptions register

## Design frozen; verification pending
- Rauthy federation and opt-in security feature compatibility.
- Midtrans sandbox callbacks, signature configuration and reconciliation.
- PostgreSQL RLS isolation and pooling behavior.
- PITR measured RPO/RTO and single-host disaster recovery.
- Module composition and custom domain/TLS behavior.

## Product-specific configuration (not generic starter kit gaps)
- Legal/tax treatment and statutory retention for a given product/jurisdiction.
- Actual plans, prices, quota names/values, features and product-specific permission names.
- Final S3 provider and SMTP provider, real credentials and DNS zone.
- Capacity sizing/benchmarks and chosen operational alert thresholds.

## Handling
Do not invent these values. Keep interfaces/configuration explicit and run technical spikes. If a mandatory vendor capability fails, raise a focused ADR and block only affected feature; proceed with independent slices. No recurring gap-discovery loop is required.
