-- Core identity links, opaque BFF sessions, audit entries, and user-scoped RLS.

CREATE TABLE core.identities (
    id uuid PRIMARY KEY CHECK ((get_byte(uuid_send(id), 6) >> 4) = 7 AND (get_byte(uuid_send(id), 8) & 192) = 128),
    user_id uuid NOT NULL REFERENCES core.users(id),
    issuer varchar(2048) NOT NULL,
    subject varchar(255) NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (issuer, subject)
);

CREATE INDEX idx_core_identities_user_id ON core.identities (user_id);

CREATE TABLE core.sessions (
    id uuid PRIMARY KEY CHECK ((get_byte(uuid_send(id), 6) >> 4) = 7 AND (get_byte(uuid_send(id), 8) & 192) = 128),
    user_id uuid NOT NULL REFERENCES core.users(id),
    token_hash varchar(128) NOT NULL UNIQUE,
    encrypted_tokens bytea NOT NULL,
    last_seen_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX idx_core_sessions_user_id ON core.sessions (user_id, created_at DESC);

CREATE TABLE core.audit_entries (
    id uuid PRIMARY KEY CHECK ((get_byte(uuid_send(id), 6) >> 4) = 7 AND (get_byte(uuid_send(id), 8) & 192) = 128),
    tenant_id uuid REFERENCES core.tenants(id),
    actor_id uuid REFERENCES core.users(id),
    action varchar(255) NOT NULL,
    target_id uuid,
    correlation_id uuid NOT NULL CHECK ((get_byte(uuid_send(correlation_id), 6) >> 4) = 7 AND (get_byte(uuid_send(correlation_id), 8) & 192) = 128),
    metadata_json jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(metadata_json) = 'object' AND pg_column_size(metadata_json) <= 65536),
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX idx_core_audit_entries_actor ON core.audit_entries (actor_id, created_at DESC);
CREATE INDEX idx_core_audit_entries_tenant ON core.audit_entries (tenant_id, created_at DESC) WHERE tenant_id IS NOT NULL;

ALTER TABLE core.identities ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.identities FORCE ROW LEVEL SECURITY;
ALTER TABLE core.sessions ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.sessions FORCE ROW LEVEL SECURITY;
ALTER TABLE core.audit_entries ENABLE ROW LEVEL SECURITY;
ALTER TABLE core.audit_entries FORCE ROW LEVEL SECURITY;

CREATE POLICY migration_only ON core.identities TO CURRENT_USER USING (true) WITH CHECK (true);
CREATE POLICY migration_only ON core.sessions TO CURRENT_USER USING (true) WITH CHECK (true);
CREATE POLICY migration_only ON core.audit_entries TO CURRENT_USER USING (true) WITH CHECK (true);

GRANT USAGE ON SCHEMA core TO saas_runtime;
GRANT SELECT, UPDATE (display_name, updated_at) ON core.users TO saas_runtime;
GRANT SELECT ON core.identities TO saas_runtime;
GRANT SELECT, UPDATE (last_seen_at, revoked_at, updated_at) ON core.sessions TO saas_runtime;
GRANT SELECT, INSERT ON core.audit_entries TO saas_runtime;

CREATE POLICY runtime_self_user ON core.users
    FOR ALL TO saas_runtime
    USING (id = NULLIF(current_setting('app.user_id', true), '')::uuid)
    WITH CHECK (id = NULLIF(current_setting('app.user_id', true), '')::uuid);

CREATE POLICY runtime_self_identities ON core.identities
    FOR SELECT TO saas_runtime
    USING (user_id = NULLIF(current_setting('app.user_id', true), '')::uuid);

CREATE POLICY runtime_self_sessions ON core.sessions
    FOR ALL TO saas_runtime
    USING (user_id = NULLIF(current_setting('app.user_id', true), '')::uuid)
    WITH CHECK (user_id = NULLIF(current_setting('app.user_id', true), '')::uuid);

CREATE POLICY runtime_self_audit_select ON core.audit_entries
    FOR SELECT TO saas_runtime
    USING (tenant_id IS NULL AND actor_id = NULLIF(current_setting('app.user_id', true), '')::uuid);

CREATE POLICY runtime_self_audit_insert ON core.audit_entries
    FOR INSERT TO saas_runtime
    WITH CHECK (actor_id IS NULL OR actor_id = NULLIF(current_setting('app.user_id', true), '')::uuid);

-- Controlled SECURITY DEFINER helpers for unauthenticated OIDC callback & session token lookup.
-- Never expose auto-linking by email: if an email already exists without (issuer, subject), reject.
CREATE OR REPLACE FUNCTION core.resolve_or_create_oidc_user(
    p_issuer text,
    p_subject text,
    p_email text,
    p_display_name text,
    p_signup_enabled boolean,
    p_new_user_id uuid,
    p_new_identity_id uuid
)
RETURNS TABLE(user_id uuid, user_status text, outcome text)
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = core, pg_catalog
AS $$
DECLARE
    v_user_id uuid;
    v_status text;
BEGIN
    SELECT i.user_id, u.status
    INTO v_user_id, v_status
    FROM core.identities i
    JOIN core.users u ON u.id = i.user_id
    WHERE i.issuer = p_issuer AND i.subject = p_subject;

    IF v_user_id IS NOT NULL THEN
        RETURN QUERY SELECT v_user_id, v_status, 'existing'::text;
        RETURN;
    END IF;

    IF NOT p_signup_enabled THEN
        RETURN QUERY SELECT NULL::uuid, NULL::text, 'signup_disabled'::text;
        RETURN;
    END IF;

    IF EXISTS (SELECT 1 FROM core.users u WHERE lower(u.email) = lower(p_email)) THEN
        RETURN QUERY SELECT NULL::uuid, NULL::text, 'email_conflict_no_autolink'::text;
        RETURN;
    END IF;

    INSERT INTO core.users (id, display_name, email, status)
    VALUES (p_new_user_id, p_display_name, p_email, 'active');

    INSERT INTO core.identities (id, user_id, issuer, subject)
    VALUES (p_new_identity_id, p_new_user_id, p_issuer, p_subject);

    RETURN QUERY SELECT p_new_user_id, 'active'::text, 'created'::text;
END;
$$;

CREATE OR REPLACE FUNCTION core.create_user_session(
    p_session_id uuid,
    p_user_id uuid,
    p_token_hash text,
    p_encrypted_tokens bytea,
    p_expires_at timestamptz
)
RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = core, pg_catalog
AS $$
BEGIN
    INSERT INTO core.sessions (id, user_id, token_hash, encrypted_tokens, expires_at)
    VALUES (p_session_id, p_user_id, p_token_hash, p_encrypted_tokens, p_expires_at);
END;
$$;

CREATE OR REPLACE FUNCTION core.authenticate_session_by_hash(
    p_token_hash text,
    p_idle_seconds bigint
)
RETURNS TABLE(session_id uuid, user_id uuid)
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = core, pg_catalog
AS $$
DECLARE
    v_session_id uuid;
    v_user_id uuid;
    v_user_status text;
BEGIN
    SELECT s.id, s.user_id, u.status
    INTO v_session_id, v_user_id, v_user_status
    FROM core.sessions s
    JOIN core.users u ON u.id = s.user_id
    WHERE s.token_hash = p_token_hash
      AND s.revoked_at IS NULL
      AND s.expires_at > now()
      AND s.last_seen_at + make_interval(secs => p_idle_seconds) > now();

    IF v_session_id IS NULL OR v_user_status <> 'active' THEN
        RETURN;
    END IF;

    UPDATE core.sessions
    SET last_seen_at = now(), updated_at = now()
    WHERE id = v_session_id;

    RETURN QUERY SELECT v_session_id, v_user_id;
END;
$$;

REVOKE ALL ON FUNCTION core.resolve_or_create_oidc_user(text, text, text, text, boolean, uuid, uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION core.create_user_session(uuid, uuid, text, bytea, timestamptz) FROM PUBLIC;
REVOKE ALL ON FUNCTION core.authenticate_session_by_hash(text, bigint) FROM PUBLIC;

GRANT EXECUTE ON FUNCTION core.resolve_or_create_oidc_user(text, text, text, text, boolean, uuid, uuid) TO saas_runtime;
GRANT EXECUTE ON FUNCTION core.create_user_session(uuid, uuid, text, bytea, timestamptz) TO saas_runtime;
GRANT EXECUTE ON FUNCTION core.authenticate_session_by_hash(text, bigint) TO saas_runtime;
