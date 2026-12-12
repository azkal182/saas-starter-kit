# End-to-end acceptance journeys

1. Anonymous visitor → marketing → verified signup (if enabled) → login → account center.
2. Authenticated user → create tenant → provisioning complete → branded tenant console → app shell.
3. Owner → invite verified recipient → accept → membership → role permission → revoke → immediate denial.
4. Tenant A user tries Tenant B API, domain, object, cursor and worker job → denied.
5. Owner → request custom domain → verify DNS ownership → TLS ready → switch hostname → unknown host denied.
6. Platform Admin → suspend tenant → business write denied → recovery console allowed → reactivate.
7. Owner → deletion request/reauth → pending 30d → restore; separate scenario expires window → idempotent purge.
8. Billing: plan → issued invoice → manual proof → authorized verification → paid → entitlement; negative partial/unverified.
9. Midtrans sandbox: initiate → duplicate/out-of-order callback → reconciliation → one settlement.
10. Subscription: overdue → grace → restricted feature → late payment → eligible restoration; scheduled cancel/change at period end.
11. Notifications/webhooks: queue → retry → delivery log → dead-letter → controlled replay.
12. Storage: signed upload/download and cross-tenant denial; API key create/rotate/revoke; flags emergency disable.
13. Optional module removed → no routes/jobs/migrations/menu, historical data retained, core unaffected.
14. Advanced SSO: only after Rauthy spike, tenant federation and account-linking negative cases.

Each journey must specify fixture data, expected HTTP results, UI state, audit event, DB invariant and automated test ownership during slice planning.
