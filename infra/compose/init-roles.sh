#!/bin/sh
set -eu

# This script runs only when the local Postgres data directory is first created.
psql --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" --set ON_ERROR_STOP=1 \
    --set migration_password="$SAAS_DEV_MIGRATION_PASSWORD" \
    --set runtime_password="$SAAS_DEV_RUNTIME_PASSWORD" <<'SQL'
CREATE ROLE saas_migration LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'migration_password';
CREATE ROLE saas_runtime LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'runtime_password';
REVOKE ALL ON DATABASE saas_dev FROM PUBLIC;
GRANT CONNECT, CREATE ON DATABASE saas_dev TO saas_migration;
GRANT CONNECT ON DATABASE saas_dev TO saas_runtime;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT CREATE ON SCHEMA public TO saas_migration;
SQL
