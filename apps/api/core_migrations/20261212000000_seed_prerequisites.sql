-- Initial Core storage for local seed. Runtime access is intentionally absent
-- until authentication, authorization and lifecycle services are implemented.
CREATE SCHEMA core;
REVOKE ALL ON SCHEMA core FROM PUBLIC;

CREATE TABLE core.users (
    id uuid PRIMARY KEY CHECK ((get_byte(uuid_send(id), 6) >> 4) = 7 AND (get_byte(uuid_send(id), 8) & 192) = 128),
    display_name varchar(255) NOT NULL,
    email varchar(255) NOT NULL UNIQUE,
    -- Seed storage currently supports only the documented active state.
    -- Other user lifecycle states need their own reviewed implementation.
    status varchar(32) NOT NULL CHECK (status = 'active'),
    deleted_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE core.tenants (
    id uuid PRIMARY KEY CHECK ((get_byte(uuid_send(id), 6) >> 4) = 7 AND (get_byte(uuid_send(id), 8) & 192) = 128),
    slug varchar(255) NOT NULL UNIQUE,
    name varchar(255) NOT NULL,
    status varchar(32) NOT NULL CHECK (status IN ('provisioning', 'provisioning_failed', 'active', 'suspended', 'pending_deletion', 'deleted')),
    previous_status varchar(32) CHECK (previous_status IN ('active', 'suspended')),
    deletion_due_at timestamptz,
    branding_json jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(branding_json) = 'object' AND pg_column_size(branding_json) <= 65536),
    version integer NOT NULL DEFAULT 1 CHECK (version > 0),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE core.memberships (
    id uuid PRIMARY KEY CHECK ((get_byte(uuid_send(id), 6) >> 4) = 7 AND (get_byte(uuid_send(id), 8) & 192) = 128),
    tenant_id uuid NOT NULL REFERENCES core.tenants(id),
    user_id uuid NOT NULL REFERENCES core.users(id),
    status varchar(32) NOT NULL CHECK (status IN ('active', 'suspended', 'revoked')),
    version integer NOT NULL DEFAULT 1 CHECK (version > 0),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, user_id), UNIQUE (tenant_id, id)
);
CREATE TABLE core.roles (
    id uuid PRIMARY KEY CHECK ((get_byte(uuid_send(id), 6) >> 4) = 7 AND (get_byte(uuid_send(id), 8) & 192) = 128),
    tenant_id uuid NOT NULL REFERENCES core.tenants(id),
    name varchar(255) NOT NULL,
    protected boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, name), UNIQUE (tenant_id, id)
);
CREATE TABLE core.membership_roles (
    tenant_id uuid NOT NULL,
    membership_id uuid NOT NULL,
    role_id uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, membership_id, role_id),
    FOREIGN KEY (tenant_id, membership_id) REFERENCES core.memberships (tenant_id, id),
    FOREIGN KEY (tenant_id, role_id) REFERENCES core.roles (tenant_id, id)
);
-- Global tables are inaccessible to application roles until explicit verified
-- self/platform authorization is implemented. Only the migration role can seed.
ALTER TABLE core.users ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.users FORCE ROW LEVEL SECURITY;
ALTER TABLE core.tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.tenants FORCE ROW LEVEL SECURITY;
CREATE POLICY migration_only ON core.users TO CURRENT_USER USING (true) WITH CHECK (true);
CREATE POLICY migration_only ON core.tenants TO CURRENT_USER USING (true) WITH CHECK (true);
ALTER TABLE core.memberships ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.memberships FORCE ROW LEVEL SECURITY;
ALTER TABLE core.roles ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.roles FORCE ROW LEVEL SECURITY;
ALTER TABLE core.membership_roles ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.membership_roles FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_scope ON core.memberships USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid) WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);
CREATE POLICY tenant_scope ON core.roles USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid) WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);
CREATE POLICY tenant_scope ON core.membership_roles USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid) WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);
