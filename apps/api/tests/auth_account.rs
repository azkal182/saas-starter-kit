//! Integration tests for Core identity, BFF sessions, CSRF, and CORE-01..CORE-04
//! against a real disposable PostgreSQL database.
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use saas_api::{config::AppConfig, crypto, router_with_config};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

async fn create_session_for_oidc_user(
    pool: &sqlx::PgPool,
    config: &AppConfig,
    issuer: &str,
    subject: &str,
    email: &str,
    display_name: &str,
) -> (Uuid, Uuid, String, String) {
    let new_user_id = Uuid::now_v7();
    let new_identity_id = Uuid::now_v7();
    let (user_id, _status, _outcome): (Option<Uuid>, Option<String>, String) = sqlx::query_as(
        "SELECT user_id, user_status, outcome FROM core.resolve_or_create_oidc_user($1, $2, $3, $4, true, $5, $6)",
    )
    .bind(issuer)
    .bind(subject)
    .bind(email)
    .bind(display_name)
    .bind(new_user_id)
    .bind(new_identity_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let user_id = user_id.expect("expected user to be resolved or created");

    let session_id = Uuid::now_v7();
    let session_token = crypto::random_token_urlsafe(32);
    let token_hash = crypto::sha256_hex(&session_token);
    let csrf_token = crypto::random_token_urlsafe(24);
    let encrypted = crypto::seal_json(
        &config.session_encryption_key,
        &serde_json::json!({ "access_token": "secret-access" }),
        session_id.as_bytes(),
    )
    .unwrap();
    let expires_at = Utc::now() + Duration::hours(1);

    sqlx::query("SELECT core.create_user_session($1, $2, $3, $4, $5)")
        .bind(session_id)
        .bind(user_id)
        .bind(&token_hash)
        .bind(&encrypted)
        .bind(expires_at)
        .execute(pool)
        .await
        .unwrap();

    (user_id, session_id, session_token, csrf_token)
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL from test-backend-db.sh"]
async fn core_auth_sessions_and_account_operations_enforce_isolation_and_csrf() {
    assert_eq!(
        std::env::var("SAAS_DISPOSABLE_RLS_TEST").as_deref(),
        Ok("1")
    );
    let runtime_url = std::env::var("DATABASE_URL").unwrap();
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&runtime_url)
        .await
        .unwrap();
    let config = AppConfig::for_test();
    let app = router_with_config(Some(pool.clone()), config.clone()).unwrap();

    // 1. Unauthenticated GET /api/v1/account/profile -> 401
    let unauth = app
        .clone()
        .oneshot(
            Request::get("/api/v1/account/profile")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    // 2. Provision User A & User B via (issuer, subject)
    let issuer = "https://localhost:8443/auth/v1/";
    let (user_a_id, session_a_id, token_a, csrf_a) = create_session_for_oidc_user(
        &pool,
        &config,
        issuer,
        "sub-alice",
        "alice-auth-test@example.com",
        "Alice Test",
    )
    .await;
    let (_user_b_id, session_b_id, _token_b, _csrf_b) = create_session_for_oidc_user(
        &pool,
        &config,
        issuer,
        "sub-bob",
        "bob-auth-test@example.com",
        "Bob Test",
    )
    .await;

    // 3. No auto-linking by email: different subject with Alice's email must be rejected
    let conflict: (Option<Uuid>, Option<String>, String) = sqlx::query_as(
        "SELECT user_id, user_status, outcome FROM core.resolve_or_create_oidc_user($1, $2, $3, $4, true, $5, $6)",
    )
    .bind(issuer)
    .bind("sub-different-alice")
    .bind("alice-auth-test@example.com")
    .bind("Impostor")
    .bind(Uuid::now_v7())
    .bind(Uuid::now_v7())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(conflict.0.is_none());
    assert_eq!(conflict.2, "email_conflict_no_autolink");

    // 4. Signup disabled rejects new user
    let disabled: (Option<Uuid>, Option<String>, String) = sqlx::query_as(
        "SELECT user_id, user_status, outcome FROM core.resolve_or_create_oidc_user($1, $2, $3, $4, false, $5, $6)",
    )
    .bind(issuer)
    .bind("sub-new-user")
    .bind("new-user@example.com")
    .bind("New")
    .bind(Uuid::now_v7())
    .bind(Uuid::now_v7())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(disabled.0.is_none());
    assert_eq!(disabled.2, "signup_disabled");

    let cookie_a = format!("saas_session={token_a}; saas_csrf={csrf_a}");

    // 5. CORE-01: GET /api/v1/account/profile returns own profile
    let profile_resp = app
        .clone()
        .oneshot(
            Request::get("/api/v1/account/profile")
                .header(header::COOKIE, &cookie_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(profile_resp.status(), StatusCode::OK);
    let profile_json: serde_json::Value =
        serde_json::from_slice(&profile_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(profile_json["id"], user_a_id.to_string());
    assert_eq!(profile_json["display_name"], "Alice Test");

    // 6. CORE-02: PATCH without CSRF -> 403; blank display_name -> 422; valid -> 200
    let no_csrf = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/v1/account/profile")
                .header(header::COOKIE, &cookie_a)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"display_name":"Updated"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(no_csrf.status(), StatusCode::FORBIDDEN);

    let invalid_name = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/v1/account/profile")
                .header(header::COOKIE, &cookie_a)
                .header("X-CSRF-Token", &csrf_a)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"display_name":"   "}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(invalid_name.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let valid_patch = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/v1/account/profile")
                .header(header::COOKIE, &cookie_a)
                .header("X-CSRF-Token", &csrf_a)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"display_name":"Alice Updated"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(valid_patch.status(), StatusCode::OK);

    // 7. CORE-03: GET /api/v1/account/sessions never leaks token_hash or encrypted_tokens
    let sessions_resp = app
        .clone()
        .oneshot(
            Request::get("/api/v1/account/sessions")
                .header(header::COOKIE, &cookie_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sessions_resp.status(), StatusCode::OK);
    let sessions_bytes = sessions_resp
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let sessions_text = std::str::from_utf8(&sessions_bytes).unwrap();
    assert!(!sessions_text.contains("token_hash"));
    assert!(!sessions_text.contains("encrypted_tokens"));
    assert!(!sessions_text.contains("secret-access"));
    let sessions_json: serde_json::Value = serde_json::from_slice(&sessions_bytes).unwrap();
    assert_eq!(sessions_json["items"].as_array().unwrap().len(), 1);
    assert_eq!(sessions_json["items"][0]["is_current"], true);

    // 8. CORE-04: Cross-user revoke returns 404 (no existence disclosure)
    let cross_revoke = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/account/sessions/{session_b_id}/revoke"))
                .header(header::COOKIE, &cookie_a)
                .header("X-CSRF-Token", &csrf_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_revoke.status(), StatusCode::NOT_FOUND);

    // 9. CORE-04: Revoking own session succeeds and immediately invalidates next request
    let self_revoke = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/account/sessions/{session_a_id}/revoke"))
                .header(header::COOKIE, &cookie_a)
                .header("X-CSRF-Token", &csrf_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(self_revoke.status(), StatusCode::OK);

    let after_revoke = app
        .oneshot(
            Request::get("/api/v1/account/profile")
                .header(header::COOKIE, &cookie_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(after_revoke.status(), StatusCode::UNAUTHORIZED);
}
