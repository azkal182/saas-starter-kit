# Core — independent specification

## Scope and dependencies
Mandatory identity, tenancy, membership, RBAC, audit and configuration. Depends on Core (except Core itself).

## Entities and persistence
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

All entities follow DATA_DICTIONARY.md, DATA_CONTRACT.md and tenant RLS rules.

## Operations, permissions, API and UI
Paths relative to `/api/v1`; `T` = `/tenants/{tenant_id}`. Request fields are body fields unless GET filters; `?` means optional. Default actors are grants, not bypasses.

| Method | Path | Permission | Default actor | Request | Response | UI | Guard / expected behavior |
|---|---|---|---|---|---|---|---|
| GET | /account/profile | self | Self | - | User | Account / Profile | Return only own profile |
| PATCH | /account/profile | self | Self | display_name | User | Account / Profile | Email change through IdP only |
| GET | /account/sessions | self | Self | - | Session[] | Account / Security | Never return token material |
| POST | /account/sessions/{id}/revoke | self | Self | - | Session | Account / Security | Revoke own session immediately |
| GET | /account/tenants | self | Self | - | Tenant[] | Account / Workspaces | Only active memberships, show tenant status |
| POST | /account/tenant-switch | self | Self | tenant_id | Tenant | Account / Switcher | Recheck membership and rotate session context |
| POST | /account/delete | self | Self | - | Operation | Account / Delete | Reauth; block last owner; revoke sessions |
| POST | /account/tenants | self | Self | name,slug | Tenant | Account / Create workspace | Self-service policy; durable provisioning |
| POST | /account/invitations/accept | self | Self | token | Membership | Account / Invitation | Verified recipient; consume atomically |
| GET | /platform/tenants | platform.tenants.read | Platform | - | Tenant[] | Admin / Tenants | Metadata only |
| POST | /platform/tenants | platform.tenants.manage | Platform | name,slug,owner_id | Tenant | Admin / Tenants | Verified owner; idempotent provisioning |
| POST | /platform/tenants/{id}/suspend | platform.tenants.manage | Platform | reason | Tenant | Admin / Tenants | Audit; business writes blocked |
| POST | /platform/tenants/{id}/reactivate | platform.tenants.manage | Platform | reason | Tenant | Admin / Tenants | Only suspended tenant |
| POST | /platform/tenants/{id}/recover-owner | platform.tenants.recover | Platform | user_id,reason,evidence_ref | Tenant | Admin / Recovery | Verified evidence; no business data bypass |
| GET | /platform/users | platform.users.read | Platform | - | User[] | Admin / Users | Minimal metadata |
| GET | /platform/audit | platform.audit.read | Platform | - | AuditEntry[] | Admin / Audit | Platform scope only |
| GET | /platform/settings | platform.settings.manage | Platform | - | Setting[] | Admin / Settings | No secrets |
| PATCH | /platform/settings/{id} | platform.settings.manage | Platform | value,version | Setting | Admin / Settings | Allowlisted keys |
| GET | T/settings | tenant.settings.read | Owner,Admin | - | Tenant | Console / Settings | Tenant scoped |
| PATCH | T/settings | tenant.settings.manage | Owner,Admin | name,slug,branding,version | Tenant | Console / Settings | Unique slug; audit |
| GET | T/memberships | tenant.members.read | Owner,Admin | - | Membership[] | Console / Members | Tenant scoped |
| POST | T/invitations | tenant.members.manage | Owner,Admin | email,role_id | Invitation | Console / Invitations | Cannot delegate beyond own authority |
| GET | T/invitations | tenant.members.read | Owner,Admin | - | Invitation[] | Console / Invitations | No token in list |
| POST | T/invitations/{id}/revoke | tenant.members.manage | Owner,Admin | - | Invitation | Console / Invitations | Pending only |
| POST | T/memberships/{id}/suspend | tenant.members.manage | Owner,Admin | - | Membership | Console / Members | Protect last owner |
| POST | T/memberships/{id}/reactivate | tenant.members.manage | Owner,Admin | - | Membership | Console / Members | Suspended only |
| POST | T/memberships/{id}/revoke | tenant.members.manage | Owner,Admin | - | Membership | Console / Members | Immediate denial; retain history |
| GET | T/roles | tenant.roles.read | Owner,Admin | - | Role[] | Console / Roles | Registered permissions only |
| POST | T/roles | tenant.roles.manage | Owner | name,permissions | Role | Console / Roles | No platform permissions |
| PATCH | T/roles/{id} | tenant.roles.manage | Owner | permissions,version | Role | Console / Roles | Protected roles immutable |
| PUT | T/memberships/{id}/roles | tenant.roles.manage | Owner | role_ids | Membership | Console / Roles | Owner changes only via ownership workflow |
| POST | T/ownership/transfer | tenant.ownership.transfer | Owner | user_id | Membership | Console / Ownership | Reauth; active target; atomic |
| GET | T/domains | tenant.domains.manage | Owner,Admin | - | Domain[] | Console / Domains | No challenge secrets after creation |
| POST | T/domains | tenant.domains.manage | Owner,Admin | hostname | Domain | Console / Domains | Reserve unique hostname |
| POST | T/domains/{id}/verify | tenant.domains.manage | Owner,Admin | - | Domain | Console / Domains | DNS proof and TLS readiness |
| DELETE | T/domains/{id} | tenant.domains.manage | Owner,Admin | - | Empty | Console / Domains | Disable routing before release |
| POST | T/deletion | tenant.delete | Owner | - | Tenant | Console / Danger zone | Reauth; 30 day window |
| POST | T/recovery | tenant.recover | Owner | - | Tenant | Console / Recovery | Restore previous state before purge |
| GET | T/audit | tenant.audit.read | Owner,Admin | - | AuditEntry[] | Console / Audit | Tenant scope only |

## Business rules and state transitions
Core has a mandatory internal durable lifecycle executor and outbox dispatcher, distinct from optional general-purpose Background Jobs. Invite delivery without Notifications uses copyable single-use link shown once to authorized inviter; with Notifications use SMTP. Default invite lifetime 7 days. Self-service enabled by default, configurable. Session cookie host-only; custom domain uses one-time audience-bound login handoff, never share cookie across unrelated domains. Suspended tenant allows only recovery/status and authorized billing payment, not business reads/writes; platform alone suspends/reactivates. Restore deletion to recorded prior state; purge begins atomically after deadline. Account deletion disables login, revokes sessions, removes/anonymizes personal fields subject to retention; never cascades tenant data. Owner recovery requires verified evidence and audit. Rauthy handles credentials and email verification; no local password store.

## Failure scenarios
- Invalid input: 422, field errors shown inline; stale version or conflicting state: 409, reload and preserve unsaved input.
- Missing authentication: 401; missing permission/entitlement: 403; foreign tenant resource: 404 without existence disclosure.
- External dependency failure: 503 or durable pending operation; UI displays retryable status, never false success.
- Repeated mutation: idempotency key returns original outcome; changed payload with same key returns 409. Transaction rollback leaves no partial business state.

## Acceptance criteria
- **CORE-01:** Given the permitted actor and valid state, `GET /account/profile` satisfies: Return only own profile. Verify response, persisted invariant and corresponding Account / Profile state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-02:** Given the permitted actor and valid state, `PATCH /account/profile` satisfies: Email change through IdP only. Verify response, persisted invariant and corresponding Account / Profile state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-03:** Given the permitted actor and valid state, `GET /account/sessions` satisfies: Never return token material. Verify response, persisted invariant and corresponding Account / Security state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-04:** Given the permitted actor and valid state, `POST /account/sessions/{id}/revoke` satisfies: Revoke own session immediately. Verify response, persisted invariant and corresponding Account / Security state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-05:** Given the permitted actor and valid state, `GET /account/tenants` satisfies: Only active memberships, show tenant status. Verify response, persisted invariant and corresponding Account / Workspaces state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-06:** Given the permitted actor and valid state, `POST /account/tenant-switch` satisfies: Recheck membership and rotate session context. Verify response, persisted invariant and corresponding Account / Switcher state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-07:** Given the permitted actor and valid state, `POST /account/delete` satisfies: Reauth; block last owner; revoke sessions. Verify response, persisted invariant and corresponding Account / Delete state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-08:** Given the permitted actor and valid state, `POST /account/tenants` satisfies: Self-service policy; durable provisioning. Verify response, persisted invariant and corresponding Account / Create workspace state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-09:** Given the permitted actor and valid state, `POST /account/invitations/accept` satisfies: Verified recipient; consume atomically. Verify response, persisted invariant and corresponding Account / Invitation state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-10:** Given the permitted actor and valid state, `GET /platform/tenants` satisfies: Metadata only. Verify response, persisted invariant and corresponding Admin / Tenants state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-11:** Given the permitted actor and valid state, `POST /platform/tenants` satisfies: Verified owner; idempotent provisioning. Verify response, persisted invariant and corresponding Admin / Tenants state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-12:** Given the permitted actor and valid state, `POST /platform/tenants/{id}/suspend` satisfies: Audit; business writes blocked. Verify response, persisted invariant and corresponding Admin / Tenants state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-13:** Given the permitted actor and valid state, `POST /platform/tenants/{id}/reactivate` satisfies: Only suspended tenant. Verify response, persisted invariant and corresponding Admin / Tenants state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-14:** Given the permitted actor and valid state, `POST /platform/tenants/{id}/recover-owner` satisfies: Verified evidence; no business data bypass. Verify response, persisted invariant and corresponding Admin / Recovery state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-15:** Given the permitted actor and valid state, `GET /platform/users` satisfies: Minimal metadata. Verify response, persisted invariant and corresponding Admin / Users state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-16:** Given the permitted actor and valid state, `GET /platform/audit` satisfies: Platform scope only. Verify response, persisted invariant and corresponding Admin / Audit state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-17:** Given the permitted actor and valid state, `GET /platform/settings` satisfies: No secrets. Verify response, persisted invariant and corresponding Admin / Settings state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-18:** Given the permitted actor and valid state, `PATCH /platform/settings/{id}` satisfies: Allowlisted keys. Verify response, persisted invariant and corresponding Admin / Settings state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-19:** Given the permitted actor and valid state, `GET T/settings` satisfies: Tenant scoped. Verify response, persisted invariant and corresponding Console / Settings state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-20:** Given the permitted actor and valid state, `PATCH T/settings` satisfies: Unique slug; audit. Verify response, persisted invariant and corresponding Console / Settings state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-21:** Given the permitted actor and valid state, `GET T/memberships` satisfies: Tenant scoped. Verify response, persisted invariant and corresponding Console / Members state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-22:** Given the permitted actor and valid state, `POST T/invitations` satisfies: Cannot delegate beyond own authority. Verify response, persisted invariant and corresponding Console / Invitations state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-23:** Given the permitted actor and valid state, `GET T/invitations` satisfies: No token in list. Verify response, persisted invariant and corresponding Console / Invitations state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-24:** Given the permitted actor and valid state, `POST T/invitations/{id}/revoke` satisfies: Pending only. Verify response, persisted invariant and corresponding Console / Invitations state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-25:** Given the permitted actor and valid state, `POST T/memberships/{id}/suspend` satisfies: Protect last owner. Verify response, persisted invariant and corresponding Console / Members state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-26:** Given the permitted actor and valid state, `POST T/memberships/{id}/reactivate` satisfies: Suspended only. Verify response, persisted invariant and corresponding Console / Members state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-27:** Given the permitted actor and valid state, `POST T/memberships/{id}/revoke` satisfies: Immediate denial; retain history. Verify response, persisted invariant and corresponding Console / Members state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-28:** Given the permitted actor and valid state, `GET T/roles` satisfies: Registered permissions only. Verify response, persisted invariant and corresponding Console / Roles state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-29:** Given the permitted actor and valid state, `POST T/roles` satisfies: No platform permissions. Verify response, persisted invariant and corresponding Console / Roles state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-30:** Given the permitted actor and valid state, `PATCH T/roles/{id}` satisfies: Protected roles immutable. Verify response, persisted invariant and corresponding Console / Roles state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-31:** Given the permitted actor and valid state, `PUT T/memberships/{id}/roles` satisfies: Owner changes only via ownership workflow. Verify response, persisted invariant and corresponding Console / Roles state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-32:** Given the permitted actor and valid state, `POST T/ownership/transfer` satisfies: Reauth; active target; atomic. Verify response, persisted invariant and corresponding Console / Ownership state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-33:** Given the permitted actor and valid state, `GET T/domains` satisfies: No challenge secrets after creation. Verify response, persisted invariant and corresponding Console / Domains state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-34:** Given the permitted actor and valid state, `POST T/domains` satisfies: Reserve unique hostname. Verify response, persisted invariant and corresponding Console / Domains state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-35:** Given the permitted actor and valid state, `POST T/domains/{id}/verify` satisfies: DNS proof and TLS readiness. Verify response, persisted invariant and corresponding Console / Domains state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-36:** Given the permitted actor and valid state, `DELETE T/domains/{id}` satisfies: Disable routing before release. Verify response, persisted invariant and corresponding Console / Domains state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-37:** Given the permitted actor and valid state, `POST T/deletion` satisfies: Reauth; 30 day window. Verify response, persisted invariant and corresponding Console / Danger zone state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-38:** Given the permitted actor and valid state, `POST T/recovery` satisfies: Restore previous state before purge. Verify response, persisted invariant and corresponding Console / Recovery state. Negative test denies unauthorized actor and cross-tenant resource where applicable.
- **CORE-39:** Given the permitted actor and valid state, `GET T/audit` satisfies: Tenant scope only. Verify response, persisted invariant and corresponding Console / Audit state. Negative test denies unauthorized actor and cross-tenant resource where applicable.

## Delivery
Implement each operation group as a vertical slice: UI data requirements and OpenAPI review, React fixture-backed screen in parallel with migration/RLS/service/API, generated client integration, real database E2E, audit and CI. No mock-only completion.
