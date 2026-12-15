# Operational API client

This package exposes a typed `openapi-fetch` client generated from `contracts/openapi/slice-0.yaml`. It currently covers health probes and the development callback scaffold only; there is no account, tenant, login or session API yet. The callback is an OIDC redirect endpoint, not a browser login implementation.

Use Node from `.nvmrc` and the pinned pnpm version in the root `package.json`:

```sh
pnpm install --frozen-lockfile --ignore-scripts
make client-generate  # after editing and reviewing OpenAPI
make contract         # Python OpenAPI validation and generated-client drift check
make client-test      # strict TypeScript and local response tests
```

Install Python dependencies from `scripts/requirements-contract.txt` for `make contract`; set `CONTRACT_PYTHON` if using a virtual environment. Do not edit `src/generated/schema.ts` by hand. Build the package before consuming its `dist` entry point. The client defaults to same-origin cookies and does not store or expose access or refresh tokens.

The OpenAPI callback query description requires exactly one of `code` and `error`; this cross-parameter rule is checked by the server but is not expressed by the generated individual optional TypeScript properties. The callback never establishes a session. The health database 503 body contains RFC 9457 fields and a UUIDv7 correlation ID.

Contract 0.2.0 adds required `detail`, `instance` and `correlation_id` fields to the database 503 response. This changes the prior 0.1.0 schema, whose `additionalProperties: false` would reject those fields; consumers validating the old schema must upgrade together with the API.
