# Portal journeys and UI contract

1. **Marketing:** landing, features, pricing only if Billing enabled, signup if allowed; SEO prerender.
2. **Auth / Account Center:** login/logout, verified signup, profile, security/passkey/MFA enrollment (opt-in), sessions/revocation, tenant switcher, invitations.
3. **SaaS Admin:** tenant management, platform users, subscriptions/invoices when Billing enabled, audit, feature/config administration. Not VPS or deployment console.
4. **Tenant Console:** membership/roles/invitations, tenant settings, branding, domains, plan/billing when enabled, recovery operations while suspended.
5. **Tenant Application:** authenticated generic shell, navigation, tenant switch, permissions, module extension slots, accessible empty states.

## UI acceptance for each slice
Implement route + navigation, loading/empty/error/forbidden, forms and validation, mutation feedback, tenant context and entitlement guards (UX only), responsive and accessible states, integration with generated typed API client. UI work starts concurrently with endpoint implementation. Backend always rechecks authorization. No production feature accepted with static placeholder data.
