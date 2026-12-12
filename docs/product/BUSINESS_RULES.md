# Approved business rules

## Identity and tenant
Public signup may be disabled by derived product; email verification before activation. Global internal user ID authoritative; unique external `(issuer, subject)` mapping, no automatic linking by email. MFA/Passkeys optional for everyone. At least one active Owner per active tenant; transfer requires reauthentication and audit. Ownerless recovery only through verified audited platform-assisted workflow. Invitation recipient-bound, expiring, revocable; separate from membership; acceptance creates membership after validation. Revocation blocks access on next request. Platform Admin has no automatic cross-tenant data privileges.

Tenant states: provisioning, provisioning_failed, active, suspended, pending_deletion, deleted. Retry provisioning idempotently. Suspended tenant: limited recovery console operations, no business writes. Owner-requested deletion requires reauth/confirmation/audit; 30-day recovery window, then idempotent purge subject to applicable retention; deleted terminal. Deleting global account checks all tenant ownerships and legally retained history.

## Billing
Subscription per tenant; monthly/yearly; no automatic trial. Upgrade/downgrade next billing period without proration; cancellation at paid period end. Invoice paid only in full. Manual payments require authorized verification; Midtrans first automated provider via adapter. Invoices issued by SaaS; user initiates payment per invoice, no requirement to auto-charge stored cards. Overdue grace configurable; after grace restrict entitlements by product policy, not tenant suspension. Issued invoices immutable; corrections through credit note/adjustment. Exact money arithmetic; IDR default configurable; plan versions and price snapshots. Refund tracked separately; payment history preserved.

## Configuration defaults
Session idle 30 min, absolute 7 days; deletion recovery 30 days; operational audit 365 days subject to legal/financial exceptions; PITR 7 days, daily backups 30 days, monthly archives 3 months; general API baseline 60 req/min/user with endpoint-specific policies; notifications 5 retries; outgoing webhooks 10 retries over 24h then dead letter. RPO target <=15 min, RTO target <=4h; not achieved until measured.

## Open constraints
No jurisdiction-specific tax rules, statutory financial retention periods, final payment gateway fee policy, or product-specific quota numbers were approved. These must be configured/decided for each derived product; never invent them.
