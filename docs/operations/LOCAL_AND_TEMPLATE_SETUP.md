# Local development and derived product setup

1. Create independent repo from GitHub template; choose product ID, brand, domains, module manifest and isolated database/IdP. Never reuse production secrets or tenant IDs across products.
2. Install pinned Rust toolchain, Node LTS, pnpm, Docker Compose; lock Cargo and pnpm dependencies.
3. Agent creates `.env.example` from registry, dev Compose with PostgreSQL/Rauthy and optional local SMTP/S3 test services; generate local secrets.
4. Implement `make dev`, `make migrate`, `make test`, `make contract`, `make seed` targets in Slice 0; these commands are required deliverables, not existing scripts. Seed synthetic tenant A/B and test users; never production data.
5. Configure OIDC redirect URIs, run migrations with separate role, start backend/frontend together; verify login and both tenant contexts.
6. Set product branding, marketing content, module feature catalog and default flags; remove disabled module routes/jobs/menu/migrations. Run minimal/full composition tests.
7. Configure isolated staging/production Compose, GHCR and restricted SSH; staging smoke then manually approve same digest to production.

No shared control plane. Product-specific business features are separate vertical slices.

For local backend setup, `make setup` creates a new private `.env` with generated development secrets and refuses to replace an existing file. If `.env.example` was already copied to `.env`, `make setup-from-example` replaces only unchanged example credential placeholders with generated values, keeps other settings such as Midtrans keys, and refuses duplicate keys. Neither command provisions production secrets.

Run `pnpm install --frozen-lockfile` once, then `make dev` to start the local Compose databases and Rauthy demo, apply the current migrations, and run both the API and Vite frontend. Open `http://127.0.0.1:5173`; set `WEB_PORT` in the shell to choose another frontend port and `API_PORT` to choose an API port (including `0` for an automatically assigned port). The frontend proxy targets the actual API address. These port overrides are shell environment variables, not settings loaded from `.env`. The Vite port must be available; startup fails instead of silently choosing another. Press Ctrl-C to stop the API and frontend; run `make dev-down` afterward to stop Compose services while retaining their volumes. `make test-dev-stack` exercises this startup with temporary credentials and a separate disposable Compose project. Rauthy uses the fixed local port 8443, which must be free for that test.

After the local Compose database is running and migrations are applied, `make seed` creates synthetic Core users and tenant records with Owner memberships. It is idempotent for the original seed and refuses conflicting data. The current seed leaves tenants in `provisioning`; the Core lifecycle executor and Rauthy identity links/login are not implemented, so these records cannot yet satisfy the login and tenant-context verification in step 5.
