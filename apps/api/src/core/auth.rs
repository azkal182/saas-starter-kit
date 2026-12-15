use crate::{AppState, core::oidc, crypto, problem::problem_response};
use axum::{
    extract::{RawQuery, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub const SESSION_COOKIE_NAME: &str = "saas_session";
pub const CSRF_COOKIE_NAME: &str = "saas_csrf";
pub const FLOW_COOKIE_NAME: &str = "saas_flow";
pub const CSRF_HEADER_NAME: &str = "x-csrf-token";

const CALLBACK_PATH: &str = "/api/v1/auth/callback";
const LOGIN_PATH: &str = "/api/v1/auth/login";
const LOGOUT_PATH: &str = "/api/v1/auth/logout";
const MAX_QUERY_BYTES: usize = 8192;
const MAX_VALUE_CHARS: usize = 2048;

#[derive(Debug, Clone)]
pub struct AuthenticatedSession {
    pub session_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
struct OidcFlowCookie {
    state: String,
    nonce: String,
    code_verifier: String,
    return_to: String,
    expires_at_unix: i64,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredOidcTokens {
    access_token: Option<String>,
    refresh_token: Option<String>,
    id_token: Option<String>,
}

pub fn extract_cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    for value in headers.get_all(header::COOKIE) {
        let Ok(raw) = value.to_str() else {
            continue;
        };
        for part in raw.split(';') {
            let trimmed = part.trim();
            if let Some((k, v)) = trimmed.split_once('=')
                && k.trim() == name
            {
                return Some(v.trim());
            }
        }
    }
    None
}

pub fn verify_csrf(headers: &HeaderMap, instance: &str) -> Result<(), Response> {
    let Some(cookie_token) = extract_cookie(headers, CSRF_COOKIE_NAME) else {
        return Err(problem_response(
            StatusCode::FORBIDDEN,
            "urn:saas-starter:problem:csrf-invalid",
            "CSRF validation failed",
            "Missing CSRF cookie.",
            instance,
        ));
    };
    let Some(header_token) = headers
        .get(CSRF_HEADER_NAME)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
    else {
        return Err(problem_response(
            StatusCode::FORBIDDEN,
            "urn:saas-starter:problem:csrf-invalid",
            "CSRF validation failed",
            "Missing X-CSRF-Token header.",
            instance,
        ));
    };
    if cookie_token.len() < 16
        || !crypto::constant_time_eq(cookie_token.as_bytes(), header_token.as_bytes())
    {
        return Err(problem_response(
            StatusCode::FORBIDDEN,
            "urn:saas-starter:problem:csrf-invalid",
            "CSRF validation failed",
            "CSRF token mismatch.",
            instance,
        ));
    }
    Ok(())
}

pub async fn authenticate_request(
    state: &AppState,
    headers: &HeaderMap,
    instance: &str,
) -> Result<AuthenticatedSession, Response> {
    let Some(pool) = &state.database else {
        return Err(problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "The configured application database did not respond.",
            instance,
        ));
    };
    let Some(raw_token) = extract_cookie(headers, SESSION_COOKIE_NAME) else {
        return Err(problem_response(
            StatusCode::UNAUTHORIZED,
            "urn:saas-starter:problem:unauthenticated",
            "Authentication required",
            "An authenticated session is required.",
            instance,
        ));
    };
    if raw_token.is_empty() || raw_token.len() > 256 {
        return Err(problem_response(
            StatusCode::UNAUTHORIZED,
            "urn:saas-starter:problem:unauthenticated",
            "Authentication required",
            "Invalid session cookie.",
            instance,
        ));
    }

    let token_hash = crypto::sha256_hex(raw_token);
    let row: Option<(Uuid, Uuid)> =
        sqlx::query_as("SELECT session_id, user_id FROM core.authenticate_session_by_hash($1, $2)")
            .bind(&token_hash)
            .bind(state.config.session_idle_seconds)
            .fetch_optional(pool)
            .await
            .map_err(|_| {
                problem_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "about:blank",
                    "Database unavailable",
                    "Unable to validate session.",
                    instance,
                )
            })?;

    match row {
        Some((session_id, user_id)) => Ok(AuthenticatedSession {
            session_id,
            user_id,
        }),
        None => Err(problem_response(
            StatusCode::UNAUTHORIZED,
            "urn:saas-starter:problem:unauthenticated",
            "Authentication required",
            "Session is missing, expired, or revoked.",
            instance,
        )),
    }
}

pub async fn begin_user_transaction(
    pool: &sqlx::PgPool,
    user_id: Uuid,
) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.user_id', $1, true)")
        .bind(user_id.to_string())
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

fn validate_return_to(raw: Option<&str>) -> Option<String> {
    let Some(val) = raw else {
        return Some("/account/profile".to_owned());
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Some("/account/profile".to_owned());
    }
    if trimmed.len() > 512
        || !trimmed.starts_with('/')
        || trimmed.starts_with("//")
        || trimmed.contains('\\')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return None;
    }
    Some(trimmed.to_owned())
}

fn cookie_secure_attr() -> &'static str {
    if std::env::var("PUBLIC_BASE_URL")
        .map(|u| u.starts_with("https://"))
        .unwrap_or(false)
    {
        "; Secure"
    } else {
        ""
    }
}

pub fn build_clear_session_cookies() -> [HeaderValue; 2] {
    let secure = cookie_secure_attr();
    [
        HeaderValue::from_str(&format!(
            "{SESSION_COOKIE_NAME}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{secure}"
        ))
        .unwrap(),
        HeaderValue::from_str(&format!(
            "{CSRF_COOKIE_NAME}=; SameSite=Lax; Path=/; Max-Age=0{secure}"
        ))
        .unwrap(),
    ]
}

fn build_clear_flow_cookie() -> HeaderValue {
    let secure = cookie_secure_attr();
    HeaderValue::from_str(&format!(
        "{FLOW_COOKIE_NAME}=; HttpOnly; SameSite=Lax; Path=/api/v1/auth; Max-Age=0{secure}"
    ))
    .unwrap()
}

pub async fn login(State(state): State<AppState>, RawQuery(query): RawQuery) -> Response {
    let mut return_to_param: Option<String> = None;
    if let Some(q) = query.as_deref() {
        if q.len() > 2048 {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "urn:saas-starter:problem:invalid-login-request",
                "Invalid login request",
                "Query string exceeds maximum length.",
                LOGIN_PATH,
            );
        }
        for (k, v) in form_urlencoded::parse(q.as_bytes()) {
            if k == "return_to" {
                return_to_param = Some(v.into_owned());
            }
        }
    }

    let Some(return_to) = validate_return_to(return_to_param.as_deref()) else {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:invalid-return-to",
            "Invalid return_to parameter",
            "return_to must be a safe relative path.",
            LOGIN_PATH,
        );
    };

    let Some(oidc_cfg) = &state.config.oidc else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "urn:saas-starter:problem:authentication-unavailable",
            "Authentication unavailable",
            "OIDC provider is not configured.",
            LOGIN_PATH,
        );
    };

    let discovery = match oidc::fetch_discovery(&state.http, oidc_cfg).await {
        Ok(d) => d,
        Err(_) => {
            return problem_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "urn:saas-starter:problem:authentication-unavailable",
                "Authentication unavailable",
                "OIDC provider discovery failed.",
                LOGIN_PATH,
            );
        }
    };

    let oauth_state = crypto::random_token_urlsafe(32);
    let nonce = crypto::random_token_urlsafe(32);
    let code_verifier = crypto::random_token_urlsafe(48);
    let code_challenge = crypto::pkce_s256_challenge(&code_verifier);

    let flow = OidcFlowCookie {
        state: oauth_state.clone(),
        nonce: nonce.clone(),
        code_verifier,
        return_to,
        expires_at_unix: Utc::now().timestamp() + 300,
    };
    let Ok(sealed_flow) =
        crypto::seal_json(&state.config.session_encryption_key, &flow, b"oidc_flow")
    else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "urn:saas-starter:problem:authentication-unavailable",
            "Authentication unavailable",
            "Unable to initialize login flow.",
            LOGIN_PATH,
        );
    };

    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let flow_cookie_val = URL_SAFE_NO_PAD.encode(sealed_flow);

    let mut auth_url = form_urlencoded::Serializer::new(String::new());
    auth_url.append_pair("response_type", "code");
    auth_url.append_pair("client_id", &oidc_cfg.client_id);
    auth_url.append_pair("redirect_uri", &oidc_cfg.redirect_uri);
    auth_url.append_pair("scope", "openid profile email");
    auth_url.append_pair("state", &oauth_state);
    auth_url.append_pair("nonce", &nonce);
    auth_url.append_pair("code_challenge", &code_challenge);
    auth_url.append_pair("code_challenge_method", "S256");
    let separator = if discovery.authorization_endpoint.contains('?') {
        "&"
    } else {
        "?"
    };
    let location = format!(
        "{}{}{}",
        discovery.authorization_endpoint,
        separator,
        auth_url.finish()
    );

    let secure = cookie_secure_attr();
    let mut response = (StatusCode::FOUND, [(header::LOCATION, location)]).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&format!(
            "{FLOW_COOKIE_NAME}={flow_cookie_val}; HttpOnly; SameSite=Lax; Path=/api/v1/auth; Max-Age=300{secure}"
        ))
        .unwrap(),
    );
    response
}

enum CallbackQuery {
    Code { state: String, code: String },
    Error { state: String },
}

fn parse_callback_query(query: &str) -> Option<CallbackQuery> {
    if query.len() > MAX_QUERY_BYTES {
        return None;
    }
    let (mut state, mut code, mut error) = (None, None, None);
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        let slot = match key.as_ref() {
            "state" => &mut state,
            "code" => &mut code,
            "error" => &mut error,
            _ => continue,
        };
        if slot.is_some() || value.is_empty() || value.chars().count() > MAX_VALUE_CHARS {
            return None;
        }
        *slot = Some(value.into_owned());
    }
    match (state, code, error) {
        (Some(state), Some(code), None) => Some(CallbackQuery::Code { state, code }),
        (Some(state), None, Some(_)) => Some(CallbackQuery::Error { state }),
        _ => None,
    }
}

pub async fn callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    RawQuery(raw_query): RawQuery,
) -> Response {
    let Some(parsed) = parse_callback_query(raw_query.as_deref().unwrap_or("")) else {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:invalid-callback",
            "Invalid callback",
            "Callback parameters are malformed.",
            CALLBACK_PATH,
        );
    };

    let (Some(oidc_cfg), Some(pool)) = (&state.config.oidc, &state.database) else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "urn:saas-starter:problem:authentication-unavailable",
            "Authentication unavailable",
            "Application authentication is not available.",
            CALLBACK_PATH,
        );
    };

    let Some(flow_b64) = extract_cookie(&headers, FLOW_COOKIE_NAME) else {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:invalid-callback",
            "Invalid callback",
            "Missing or expired login flow cookie.",
            CALLBACK_PATH,
        );
    };

    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let Ok(flow_bytes) = URL_SAFE_NO_PAD.decode(flow_b64) else {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:invalid-callback",
            "Invalid callback",
            "Malformed login flow cookie.",
            CALLBACK_PATH,
        );
    };
    let Ok(flow) = crypto::open_json::<OidcFlowCookie>(
        &state.config.session_encryption_key,
        &flow_bytes,
        b"oidc_flow",
    ) else {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:invalid-callback",
            "Invalid callback",
            "Invalid login flow cookie.",
            CALLBACK_PATH,
        );
    };

    let now_unix = Utc::now().timestamp();
    if flow.expires_at_unix < now_unix {
        let mut resp = problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:invalid-callback",
            "Login flow expired",
            "The OIDC login flow expired; please start sign-in again.",
            CALLBACK_PATH,
        );
        resp.headers_mut()
            .append(header::SET_COOKIE, build_clear_flow_cookie());
        return resp;
    }

    let (query_state, code) = match parsed {
        CallbackQuery::Code { state, code } => (state, code),
        CallbackQuery::Error { state: err_state } => {
            if !crypto::constant_time_eq(flow.state.as_bytes(), err_state.as_bytes()) {
                let mut resp = problem_response(
                    StatusCode::BAD_REQUEST,
                    "urn:saas-starter:problem:invalid-callback",
                    "Invalid OIDC state",
                    "OIDC state parameter did not match the active login flow.",
                    CALLBACK_PATH,
                );
                resp.headers_mut()
                    .append(header::SET_COOKIE, build_clear_flow_cookie());
                return resp;
            }
            let mut resp = problem_response(
                StatusCode::BAD_REQUEST,
                "urn:saas-starter:problem:oidc-provider-error",
                "Authentication cancelled or denied",
                "The identity provider returned an authorization error.",
                CALLBACK_PATH,
            );
            resp.headers_mut()
                .append(header::SET_COOKIE, build_clear_flow_cookie());
            return resp;
        }
    };

    if !crypto::constant_time_eq(flow.state.as_bytes(), query_state.as_bytes()) {
        let mut resp = problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:invalid-callback",
            "Invalid OIDC state",
            "OIDC state parameter did not match the active login flow.",
            CALLBACK_PATH,
        );
        resp.headers_mut()
            .append(header::SET_COOKIE, build_clear_flow_cookie());
        return resp;
    }

    let discovery = match oidc::fetch_discovery(&state.http, oidc_cfg).await {
        Ok(d) => d,
        Err(_) => {
            return problem_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "urn:saas-starter:problem:authentication-unavailable",
                "Authentication unavailable",
                "OIDC provider discovery failed.",
                CALLBACK_PATH,
            );
        }
    };

    let token_resp = match oidc::exchange_code(
        &state.http,
        oidc_cfg,
        &discovery.token_endpoint,
        &code,
        &flow.code_verifier,
    )
    .await
    {
        Ok(t) => t,
        Err(_) => {
            let mut resp = problem_response(
                StatusCode::BAD_REQUEST,
                "urn:saas-starter:problem:oidc-token-exchange-failed",
                "Token exchange failed",
                "Unable to exchange authorization code with the identity provider.",
                CALLBACK_PATH,
            );
            resp.headers_mut()
                .append(header::SET_COOKIE, build_clear_flow_cookie());
            return resp;
        }
    };

    let Some(id_token) = token_resp.id_token.as_deref() else {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "urn:saas-starter:problem:oidc-invalid-id-token",
            "Invalid ID token",
            "Identity provider did not return an ID token.",
            CALLBACK_PATH,
        );
    };

    let jwks = match oidc::fetch_jwks(&state.http, &discovery.jwks_uri).await {
        Ok(j) => j,
        Err(_) => {
            return problem_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "urn:saas-starter:problem:authentication-unavailable",
                "Authentication unavailable",
                "Unable to fetch identity provider signing keys.",
                CALLBACK_PATH,
            );
        }
    };

    let verified = match oidc::verify_id_token_with_jwks(
        id_token,
        &oidc_cfg.issuer,
        &oidc_cfg.client_id,
        &flow.nonce,
        now_unix,
        &jwks,
    ) {
        Ok(v) => v,
        Err(reason) => {
            let mut resp = problem_response(
                StatusCode::FORBIDDEN,
                "urn:saas-starter:problem:oidc-invalid-id-token",
                "ID token verification failed",
                reason,
                CALLBACK_PATH,
            );
            resp.headers_mut()
                .append(header::SET_COOKIE, build_clear_flow_cookie());
            return resp;
        }
    };

    let new_user_id = Uuid::now_v7();
    let new_identity_id = Uuid::now_v7();
    let resolved: (Option<Uuid>, Option<String>, String) = match sqlx::query_as(
        "SELECT user_id, user_status, outcome FROM core.resolve_or_create_oidc_user($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&verified.issuer)
    .bind(&verified.subject)
    .bind(&verified.email)
    .bind(&verified.display_name)
    .bind(state.config.signup_enabled)
    .bind(new_user_id)
    .bind(new_identity_id)
    .fetch_one(pool)
    .await
    {
        Ok(row) => row,
        Err(_) => {
            return problem_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "about:blank",
                "Database unavailable",
                "Unable to resolve user identity.",
                CALLBACK_PATH,
            );
        }
    };

    let (user_id, outcome) = match resolved {
        (Some(uid), Some(status), outcome) if status == "active" => (uid, outcome),
        (Some(_), Some(_), _) => {
            return problem_response(
                StatusCode::FORBIDDEN,
                "urn:saas-starter:problem:account-inactive",
                "Account inactive",
                "This user account is not active.",
                CALLBACK_PATH,
            );
        }
        (_, _, outcome) if outcome == "signup_disabled" => {
            return problem_response(
                StatusCode::FORBIDDEN,
                "urn:saas-starter:problem:signup-disabled",
                "Signup disabled",
                "Self-service account signup is disabled for this deployment.",
                CALLBACK_PATH,
            );
        }
        (_, _, outcome) if outcome == "email_conflict_no_autolink" => {
            return problem_response(
                StatusCode::FORBIDDEN,
                "urn:saas-starter:problem:identity-link-required",
                "Account linking required",
                "An account with this email already exists and cannot be linked automatically.",
                CALLBACK_PATH,
            );
        }
        _ => {
            return problem_response(
                StatusCode::FORBIDDEN,
                "urn:saas-starter:problem:authentication-denied",
                "Authentication denied",
                "Unable to authenticate user.",
                CALLBACK_PATH,
            );
        }
    };

    let session_id = Uuid::now_v7();
    let session_token = crypto::random_token_urlsafe(32);
    let token_hash = crypto::sha256_hex(&session_token);
    let csrf_token = crypto::random_token_urlsafe(24);
    let expires_at: DateTime<Utc> =
        Utc::now() + Duration::seconds(state.config.session_absolute_seconds);

    let stored_tokens = StoredOidcTokens {
        access_token: token_resp.access_token,
        refresh_token: token_resp.refresh_token,
        id_token: token_resp.id_token,
    };
    let Ok(encrypted_tokens) = crypto::seal_json(
        &state.config.session_encryption_key,
        &stored_tokens,
        session_id.as_bytes(),
    ) else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "urn:saas-starter:problem:authentication-unavailable",
            "Authentication unavailable",
            "Unable to encrypt session tokens.",
            CALLBACK_PATH,
        );
    };

    if sqlx::query("SELECT core.create_user_session($1, $2, $3, $4, $5)")
        .bind(session_id)
        .bind(user_id)
        .bind(&token_hash)
        .bind(&encrypted_tokens)
        .bind(expires_at)
        .execute(pool)
        .await
        .is_err()
    {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to persist user session.",
            CALLBACK_PATH,
        );
    }

    if let Ok(mut tx) = begin_user_transaction(pool, user_id).await {
        let _ = sqlx::query(
            "INSERT INTO core.audit_entries (id, actor_id, action, target_id, correlation_id, metadata_json) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::now_v7())
        .bind(user_id)
        .bind("auth.login.succeeded")
        .bind(session_id)
        .bind(Uuid::now_v7())
        .bind(serde_json::json!({ "outcome": outcome }))
        .execute(&mut *tx)
        .await;
        let _ = tx.commit().await;
    }

    let secure = cookie_secure_attr();
    let max_age = state.config.session_absolute_seconds;
    let mut response = (StatusCode::FOUND, [(header::LOCATION, flow.return_to)]).into_response();
    let resp_headers = response.headers_mut();
    resp_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp_headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    resp_headers.append(header::SET_COOKIE, build_clear_flow_cookie());
    resp_headers.append(
        header::SET_COOKIE,
        HeaderValue::from_str(&format!(
            "{SESSION_COOKIE_NAME}={session_token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}{secure}"
        ))
        .unwrap(),
    );
    resp_headers.append(
        header::SET_COOKIE,
        HeaderValue::from_str(&format!(
            "{CSRF_COOKIE_NAME}={csrf_token}; SameSite=Lax; Path=/; Max-Age={max_age}{secure}"
        ))
        .unwrap(),
    );
    response
}

pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let session = match authenticate_request(&state, &headers, LOGOUT_PATH).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if let Err(resp) = verify_csrf(&headers, LOGOUT_PATH) {
        return resp;
    }
    let Some(pool) = &state.database else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Database is unavailable.",
            LOGOUT_PATH,
        );
    };

    let Ok(mut tx) = begin_user_transaction(pool, session.user_id).await else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to open user transaction.",
            LOGOUT_PATH,
        );
    };

    if sqlx::query(
        "UPDATE core.sessions SET revoked_at = COALESCE(revoked_at, now()), updated_at = now() WHERE id = $1",
    )
    .bind(session.session_id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to revoke session.",
            LOGOUT_PATH,
        );
    }

    let _ = sqlx::query(
        "INSERT INTO core.audit_entries (id, actor_id, action, target_id, correlation_id, metadata_json) VALUES ($1, $2, $3, $4, $5, '{}'::jsonb)",
    )
    .bind(Uuid::now_v7())
    .bind(session.user_id)
    .bind("auth.logout")
    .bind(session.session_id)
    .bind(Uuid::now_v7())
    .execute(&mut *tx)
    .await;

    if tx.commit().await.is_err() {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to commit logout.",
            LOGOUT_PATH,
        );
    }

    let mut response = StatusCode::NO_CONTENT.into_response();
    for cookie in build_clear_session_cookies() {
        response.headers_mut().append(header::SET_COOKIE, cookie);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::{parse_callback_query, validate_return_to};

    #[test]
    fn validates_safe_relative_return_to_only() {
        assert_eq!(
            validate_return_to(None).as_deref(),
            Some("/account/profile")
        );
        assert_eq!(
            validate_return_to(Some("/account/security")).as_deref(),
            Some("/account/security")
        );
        assert!(validate_return_to(Some("https://evil.example")).is_none());
        assert!(validate_return_to(Some("//evil.example")).is_none());
        assert!(validate_return_to(Some("/\\evil")).is_none());
    }

    #[test]
    fn callback_query_requires_state_and_code_xor_error() {
        assert!(parse_callback_query("").is_none());
        assert!(parse_callback_query("state=abc").is_none());
        assert!(parse_callback_query("state=abc&code=1&error=x").is_none());
        assert!(parse_callback_query("state=abc&code=1").is_some());
        assert!(parse_callback_query("state=abc&error=access_denied").is_some());
    }
}
