# Local development and derived product setup

1. Create independent repo from GitHub template; choose product ID, brand, domains, module manifest and isolated database/IdP. Never reuse production secrets or tenant IDs across products.
2. Install pinned Rust toolchain, Node LTS, pnpm, Docker Compose; lock Cargo and pnpm dependencies.
3. Agent creates `.env.example` from registry, dev Compose with PostgreSQL/Rauthy and optional local SMTP/S3 test services; generate local secrets.
4. Implement `make dev`, `make migrate`, `make test`, `make contract`, `make seed` targets in Slice 0; these commands are required deliverables, not existing scripts. Seed synthetic tenant A/B and test users; never production data.
5. Configure OIDC redirect URIs, run migrations with separate role, start backend/frontend together; verify login and both tenant contexts.
6. Set product branding, marketing content, module feature catalog and default flags; remove disabled module routes/jobs/menu/migrations. Run minimal/full composition tests.
7. Configure isolated staging/production Compose, GHCR and restricted SSH; staging smoke then manually approve same digest to production.

No shared control plane. Product-specific business features are separate vertical slices.
