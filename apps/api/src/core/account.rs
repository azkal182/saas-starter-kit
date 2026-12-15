use crate::{
    AppState,
    core::auth::{
        authenticate_request, begin_user_transaction, build_clear_session_cookies, verify_csrf,
    },
    problem::{FieldError, problem_response, problem_response_with_errors},
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const PROFILE_PATH: &str = "/api/v1/account/profile";
const SESSIONS_PATH: &str = "/api/v1/account/sessions";

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AccountProfile {
    pub id: Uuid,
    pub display_name: String,
    pub email: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAccountProfileRequest {
    pub display_name: String,
}

#[derive(Debug, sqlx::FromRow)]
struct SessionRow {
    id: Uuid,
    created_at: DateTime<Utc>,
    last_seen_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct AccountSession {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub is_current: bool,
}

#[derive(Debug, Serialize)]
pub struct AccountSessionList {
    pub items: Vec<AccountSession>,
}

pub async fn get_profile(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let session = match authenticate_request(&state, &headers, PROFILE_PATH).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    let Some(pool) = &state.database else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Database is unavailable.",
            PROFILE_PATH,
        );
    };

    let Ok(mut tx) = begin_user_transaction(pool, session.user_id).await else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to open user transaction.",
            PROFILE_PATH,
        );
    };

    let profile: Option<AccountProfile> = sqlx::query_as(
        "SELECT id, display_name, email, status, created_at, updated_at FROM core.users WHERE id = $1",
    )
    .bind(session.user_id)
    .fetch_optional(&mut *tx)
    .await
    .ok()
    .flatten();

    let _ = tx.commit().await;
    match profile {
        Some(p) => (StatusCode::OK, Json(p)).into_response(),
        None => problem_response(
            StatusCode::UNAUTHORIZED,
            "urn:saas-starter:problem:unauthenticated",
            "Authentication required",
            "User account not found.",
            PROFILE_PATH,
        ),
    }
}

pub async fn update_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdateAccountProfileRequest>,
) -> Response {
    let session = match authenticate_request(&state, &headers, PROFILE_PATH).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if let Err(resp) = verify_csrf(&headers, PROFILE_PATH) {
        return resp;
    }

    let trimmed = payload.display_name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 255 {
        return problem_response_with_errors(
            StatusCode::UNPROCESSABLE_ENTITY,
            "urn:saas-starter:problem:validation-error",
            "Validation failed",
            "One or more fields are invalid.",
            PROFILE_PATH,
            vec![FieldError {
                field: "display_name".to_owned(),
                message: "display_name must be between 1 and 255 characters.".to_owned(),
            }],
        );
    }

    let Some(pool) = &state.database else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Database is unavailable.",
            PROFILE_PATH,
        );
    };

    let Ok(mut tx) = begin_user_transaction(pool, session.user_id).await else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to open user transaction.",
            PROFILE_PATH,
        );
    };

    let updated: Option<AccountProfile> = match sqlx::query_as(
        "UPDATE core.users SET display_name = $1, updated_at = now() WHERE id = $2 RETURNING id, display_name, email, status, created_at, updated_at",
    )
    .bind(trimmed)
    .bind(session.user_id)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(row) => row,
        Err(_) => {
            return problem_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "about:blank",
                "Database unavailable",
                "Unable to update profile.",
                PROFILE_PATH,
            );
        }
    };

    let Some(profile) = updated else {
        return problem_response(
            StatusCode::UNAUTHORIZED,
            "urn:saas-starter:problem:unauthenticated",
            "Authentication required",
            "User account not found.",
            PROFILE_PATH,
        );
    };

    let _ = sqlx::query(
        "INSERT INTO core.audit_entries (id, actor_id, action, target_id, correlation_id, metadata_json) VALUES ($1, $2, $3, $4, $5, '{}'::jsonb)",
    )
    .bind(Uuid::now_v7())
    .bind(session.user_id)
    .bind("account.profile.updated")
    .bind(session.user_id)
    .bind(Uuid::now_v7())
    .execute(&mut *tx)
    .await;

    if tx.commit().await.is_err() {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to commit profile update.",
            PROFILE_PATH,
        );
    }

    (StatusCode::OK, Json(profile)).into_response()
}

pub async fn list_sessions(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let session = match authenticate_request(&state, &headers, SESSIONS_PATH).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    let Some(pool) = &state.database else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Database is unavailable.",
            SESSIONS_PATH,
        );
    };

    let Ok(mut tx) = begin_user_transaction(pool, session.user_id).await else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to open user transaction.",
            SESSIONS_PATH,
        );
    };

    let rows: Vec<SessionRow> = match sqlx::query_as(
        "SELECT id, created_at, last_seen_at, expires_at, revoked_at FROM core.sessions ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&mut *tx)
    .await
    {
        Ok(r) => r,
        Err(_) => {
            return problem_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "about:blank",
                "Database unavailable",
                "Unable to load sessions.",
                SESSIONS_PATH,
            );
        }
    };

    let _ = tx.commit().await;
    let items = rows
        .into_iter()
        .map(|row| AccountSession {
            id: row.id,
            created_at: row.created_at,
            last_seen_at: row.last_seen_at,
            expires_at: row.expires_at,
            revoked_at: row.revoked_at,
            is_current: row.id == session.session_id,
        })
        .collect();

    (StatusCode::OK, Json(AccountSessionList { items })).into_response()
}

pub async fn revoke_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_id): Path<Uuid>,
) -> Response {
    let instance = format!("/api/v1/account/sessions/{target_id}/revoke");
    let session = match authenticate_request(&state, &headers, &instance).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if let Err(resp) = verify_csrf(&headers, &instance) {
        return resp;
    }

    let Some(pool) = &state.database else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Database is unavailable.",
            instance,
        );
    };

    let Ok(mut tx) = begin_user_transaction(pool, session.user_id).await else {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to open user transaction.",
            instance,
        );
    };

    let row: Option<SessionRow> = match sqlx::query_as(
        "UPDATE core.sessions SET revoked_at = COALESCE(revoked_at, now()), updated_at = now() WHERE id = $1 RETURNING id, created_at, last_seen_at, expires_at, revoked_at",
    )
    .bind(target_id)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(r) => r,
        Err(_) => {
            return problem_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "about:blank",
                "Database unavailable",
                "Unable to revoke session.",
                instance,
            );
        }
    };

    let Some(revoked) = row else {
        return problem_response(
            StatusCode::NOT_FOUND,
            "urn:saas-starter:problem:session-not-found",
            "Session not found",
            "No matching session exists for the authenticated account.",
            instance,
        );
    };

    let _ = sqlx::query(
        "INSERT INTO core.audit_entries (id, actor_id, action, target_id, correlation_id, metadata_json) VALUES ($1, $2, $3, $4, $5, '{}'::jsonb)",
    )
    .bind(Uuid::now_v7())
    .bind(session.user_id)
    .bind("account.session.revoked")
    .bind(revoked.id)
    .bind(Uuid::now_v7())
    .execute(&mut *tx)
    .await;

    if tx.commit().await.is_err() {
        return problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "about:blank",
            "Database unavailable",
            "Unable to commit session revocation.",
            instance,
        );
    }

    let is_current = revoked.id == session.session_id;
    let mut response = (
        StatusCode::OK,
        Json(AccountSession {
            id: revoked.id,
            created_at: revoked.created_at,
            last_seen_at: revoked.last_seen_at,
            expires_at: revoked.expires_at,
            revoked_at: revoked.revoked_at,
            is_current,
        }),
    )
        .into_response();

    if is_current {
        for cookie in build_clear_session_cookies() {
            response.headers_mut().append(header::SET_COOKIE, cookie);
        }
    }

    response
}
