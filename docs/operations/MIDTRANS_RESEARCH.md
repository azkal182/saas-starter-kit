# Midtrans integration research

Research date: 2026-12-12. This records provider documentation and separate observations; it is not a claim that the Billing module or the sandbox spike is complete.

## Credentials and environments

[Midtrans Access Keys](https://docs.midtrans.com/docs/access-keys) distinguishes API Server Keys, Client Key and Signature Secret Key. Server Keys can have individual permission/expiry and are sent only from the server; refund requires the relevant capability. The signature secret is used for notification and some response signatures. Midtrans describes a compatibility period for older merchants in which its value initially matched the previous server key; do not assume the values remain identical. Rotation can leave old signed notifications in flight. Key permission, merchant capability and account configuration are separate concerns.

Snap test initiation uses `https://app.sandbox.midtrans.com/snap/v1/transactions`; server-side status and refund use `https://api.sandbox.midtrans.com`. Sandbox and production credentials are separate. Only use [sandbox simulators](https://docs.midtrans.com/docs/testing-payment-on-sandbox) for sandbox transactions: do not pay a sandbox QR with a real wallet or bank.

## Notification and status

The provider's [webhook documentation](https://docs.midtrans.com/docs/https-notification-webhooks) defines `signature_key` as SHA-512 over the concatenation of `order_id`, `status_code`, the original `gross_amount` string and the Signature Secret Key. `transaction_status` is not among these signature inputs; a signature match alone does not authenticate that field. Independently check the order, exact amount and currency, and reconcile the current provider state before settlement, as required by the project's Billing contract. Process duplicate and out-of-order events idempotently; a pending notification must not undo settlement. Accept extra JSON fields for provider evolution.

Midtrans documents distinct retry behavior for webhook response codes, including no retry on 2xx, one retry on 500 and four on 503. This describes the **merchant webhook's HTTP response**, not the `status_code` field inside a refund response. A webhook acknowledgement is not evidence that the application's financial state was safely applied. GET status is the reconciliation source; a Snap order may not be found until a payment method is selected ([Snap advanced features](https://docs.midtrans.com/docs/snap-advanced-feature)).

## Refund

The [Refund API](https://docs.midtrans.com/reference/refund-transaction) requires a settled transaction, supports QRIS and selected other payment methods, and may require merchant activation. A stable `refund_key` identifies a logical refund: provider documentation says retries for the same refund use the same key, with a maximum seven-day retry window. Record the intent before calling, reconcile ambiguous outcomes, and do not create a new logical refund blindly. A response with `status_code` 200 is an acknowledgement, not automatically proof of final bank confirmation; the documentation describes later notification containing `bank_confirmed_at` for bank/provider confirmation. Exact behavior is payment-method-specific and must be tested.

For static GoPay QRIS, the endpoint must use the Midtrans transaction ID, not the merchant order ID. The provider's [technical FAQ](https://docs.midtrans.com/docs/technical-faq) says QRIS codes generated through its API are dynamic, unlike reusable static merchant QR codes. The two project experiments were Snap API-created QRIS transactions; no evidence establishes that the static-QRIS restriction caused their errors.

## Evidence from this project

- Two synthetic IDR 10,000 QRIS orders reached settlement. A real notification for the second order matched its order, amount and Signature Secret Key; GET status reported settlement. These checks do not implement the application's webhook or prove duplicate/out-of-order handling.
- The status response signature matched the configured Signature Secret Key and did not match the configured Server Key. This is an observation for this sandbox account, not a general assertion that key values can never coincide.
- Refund attempts for both orders returned JSON `status_code` `500`. One retry on the second order used its transaction ID and the same refund key after checking status, and returned the same code. Later GET status showed settlement with no refund records. The detailed error message was not retained, so root cause and refund capability remain unverified; see [ADR-016](../decisions/ADR-016.md).
- Remaining provider spike work includes actual duplicate/out-of-order handling and successful refund/reconciliation evidence. The user-reported key permissions do not by themselves prove merchant refund activation.
