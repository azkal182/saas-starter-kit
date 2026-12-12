# Logical ERD

Derived from the revised logical dictionary; external ERD was not supplied for reconciliation.

```mermaid
erDiagram
 USER ||--o{ IDENTITY : links
 USER ||--o{ SESSION : owns
 USER ||--o{ MEMBERSHIP : joins
 TENANT ||--o{ MEMBERSHIP : contains
 TENANT ||--o{ INVITATION : issues
 TENANT ||--o{ DOMAIN : owns
 TENANT ||--o{ ROLE : defines
 MEMBERSHIP ||--o{ MEMBERSHIP_ROLE : assigned
 ROLE ||--o{ MEMBERSHIP_ROLE : grants
 PLAN ||--o{ PLAN_VERSION : versions
 TENANT ||--o{ SUBSCRIPTION : subscribes
 PLAN_VERSION ||--o{ SUBSCRIPTION : selects
 SUBSCRIPTION ||--o{ INVOICE : generates
 INVOICE ||--o{ PAYMENT_ATTEMPT : receives
 PAYMENT_ATTEMPT ||--o{ REFUND : refunds
 INVOICE ||--o{ ADJUSTMENT : corrects
 FEATURE ||--o{ PLAN_GRANT : grants
 FEATURE ||--o{ TENANT_GRANT : overrides
 TENANT ||--o{ TENANT_GRANT : receives
 TENANT ||--o{ USAGE_EVENT : records
 METRIC ||--o{ USAGE_EVENT : measures
 TENANT ||--o{ OBJECT : stores
 TENANT ||--o{ WEBHOOK_ENDPOINT : configures
 WEBHOOK_ENDPOINT ||--o{ WEBHOOK_DELIVERY : sends
 TENANT ||--o{ API_KEY : issues
 FLAG ||--o{ FLAG_OVERRIDE : overrides
 TENANT ||--o{ SSO_CONNECTION : configures
```

See DATA_DICTIONARY for all logical tables including jobs, audit, outbox and lifecycle records.
