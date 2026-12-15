use axum::{
    Json, Router,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use sqlx::PgPool;
use std::time::Duration;

pub mod config;
pub mod core;
pub mod crypto;
pub mod module_migrations;
pub mod module_registry;
pub mod problem;
pub mod tenant_transaction;

#[derive(Clone)]
pub struct AppState {
    pub database: Option<PgPool>,
    pub config: config::AppConfig,
    pub http: reqwest::Client,
}

impl AppState {
    pub fn new(database: Option<PgPool>, config: config::AppConfig) -> Result<Self, String> {
        let allow_insecure = config
            .oidc
            .as_ref()
            .map(|o| o.allow_insecure_localhost_tls)
            .unwrap_or(false);
        let http = core::oidc::build_http_client(allow_insecure)?;
        Ok(Self {
            database,
            config,
            http,
        })
    }
}

fn foundation_routes(router: Router<AppState>) -> Router<AppState> {
    router
        .route("/health/live", get(liveness))
        .route("/health/database", get(database_health))
}

/// Build routes only from validated, statically registered components.
pub fn router_for_state(
    modules: &[&module_registry::ModuleManifest],
    state: AppState,
) -> Result<Router, String> {
    let mut router = Router::new();
    for module in module_registry::validate(modules)? {
        router = (module.register_routes)(router);
    }
    Ok(router.with_state(state))
}

/// Convenience wrapper for tests and simple callers without custom config.
pub fn router_for(
    modules: &[&module_registry::ModuleManifest],
    database: Option<PgPool>,
) -> Result<Router, String> {
    let state = AppState::new(database, config::AppConfig::for_test())?;
    router_for_state(modules, state)
}

/// Construct the routes of the compiled application components.
pub fn router(database: Option<PgPool>) -> Router {
    router_for(module_registry::REGISTERED, database)
        .expect("compiled module registration must be valid")
}

pub fn router_with_config(
    database: Option<PgPool>,
    config: config::AppConfig,
) -> Result<Router, String> {
    let state = AppState::new(database, config)?;
    router_for_state(module_registry::REGISTERED, state)
}

async fn liveness() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "alive" }))
}

async fn database_health(State(state): State<AppState>) -> Response {
    if let Some(pool) = state.database {
        let result = tokio::time::timeout(
            Duration::from_secs(3),
            sqlx::query("SELECT 1").execute(&pool),
        )
        .await;
        if matches!(result, Ok(Ok(_))) {
            return Json(serde_json::json!({"status": "available"})).into_response();
        }
    }
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [(header::CONTENT_TYPE, "application/problem+json")],
        serde_json::json!({
            "type": "about:blank",
            "title": "Database unavailable",
            "status": 503,
            "detail": "The configured application database did not respond.",
            "instance": "/health/database",
            "correlation_id": uuid::Uuid::now_v7().to_string()
        })
        .to_string(),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn liveness_returns_documented_json() {
        let response = super::router(None)
            .oneshot(Request::get("/health/live").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
            serde_json::json!({"status": "alive"})
        );
    }

    #[tokio::test]
    async fn unauthenticated_account_routes_fail_closed_and_unimplemented_routes_return_404() {
        let profile_resp = super::router(None)
            .oneshot(
                Request::get("/api/v1/account/profile")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(profile_resp.status(), StatusCode::SERVICE_UNAVAILABLE);

        let platform_resp = super::router(None)
            .oneshot(
                Request::get("/api/v1/platform/tenants")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(platform_resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn omitted_component_does_not_register_its_routes() {
        let router = super::router_for(&[], None).unwrap();
        let response = router
            .oneshot(Request::get("/health/live").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn minimal_foundation_composition_exposes_only_health_routes() {
        use crate::module_registry::{AUTH_SCAFFOLD, CORE_STORAGE, FOUNDATION};
        let minimal = super::router_for(&[&FOUNDATION], None).unwrap();
        let live = minimal
            .clone()
            .oneshot(Request::get("/health/live").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(live.status(), StatusCode::OK);
        let callback = minimal
            .oneshot(
                Request::get("/api/v1/auth/callback?state=s&code=c")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(callback.status(), StatusCode::NOT_FOUND);
        let core_with_auth =
            super::router_for(&[&CORE_STORAGE, &AUTH_SCAFFOLD, &FOUNDATION], None).unwrap();
        let callback = core_with_auth
            .oneshot(
                Request::get("/api/v1/auth/callback?state=s&code=c")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(callback.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(super::router_for(&[&CORE_STORAGE], None).is_err());
    }

    #[tokio::test]
    async fn database_health_fails_closed_when_unconfigured() {
        let response = super::router(None)
            .oneshot(
                Request::get("/health/database")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "application/problem+json"
        );
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let problem: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(problem["instance"], "/health/database");
        assert_eq!(
            uuid::Uuid::parse_str(problem["correlation_id"].as_str().unwrap())
                .unwrap()
                .get_version_num(),
            7
        );
    }
}
