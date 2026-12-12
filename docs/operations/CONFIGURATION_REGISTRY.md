# Configuration registry

Secrets supplied through protected environment/files, never frontend bundle. Validate required settings at startup; production fails closed.

| Key | Default / requirement |
|---|---|
| APP_ENV | development/staging/production required |
| PUBLIC_BASE_URL | required HTTPS in deployed environments |
| TENANT_BASE_DOMAIN | required |
| DATABASE_URL | runtime role secret |
| MIGRATION_DATABASE_URL | migration-only secret |
| RAUTHY_DATABASE_URL | separate IdP DB secret |
| OIDC_ISSUER | required |
| OIDC_CLIENT_ID | required |
| OIDC_CLIENT_SECRET | secret |
| SESSION_ENCRYPTION_KEY | secret |
| SESSION_IDLE_SECONDS | 1800 |
| SESSION_ABSOLUTE_SECONDS | 604800 |
| SIGNUP_ENABLED | true |
| TENANT_SELF_SERVICE | true |
| INVITE_TTL_SECONDS | 604800 |
| TENANT_DELETE_DAYS | 30 |
| AUDIT_RETENTION_DAYS | 365 |
| API_RATE_PER_MINUTE | 60 |
| SENSITIVE_RATE_PER_MINUTE | 5 |
| BILLING_CURRENCY | IDR |
| BILLING_GRACE_DAYS | 7 |
| MIDTRANS_SERVER_KEY | required if Midtrans enabled |
| MIDTRANS_SIGNATURE_SECRET_KEY | merchant-specific secret; validate in spike |
| MIDTRANS_ENV | sandbox for staging |
| SMTP_HOST / SMTP_PORT / SMTP_USER / SMTP_PASSWORD / SMTP_FROM | required if Notifications enabled |
| S3_ENDPOINT / S3_REGION / S3_BUCKET / S3_ACCESS_KEY / S3_SECRET_KEY | required if Storage enabled |
| S3_UPLOAD_MAX_BYTES | 26214400 |
| OTEL_EXPORTER_OTLP_ENDPOINT | optional collector |
| BACKUP_BUCKET / BACKUP_ENCRYPTION_KEY | required production |
| PITR_RETENTION_DAYS | 7 |
| BACKUP_DAILY_DAYS | 30 |
| BACKUP_MONTHLY_MONTHS | 3 |
| NOTIFICATION_MAX_ATTEMPTS | 5 total |
| WEBHOOK_MAX_ATTEMPTS | 10 total |
| WEBHOOK_RETRY_WINDOW_SECONDS | 86400 |
