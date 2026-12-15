pub mod account;
pub mod auth;
pub mod oidc;

use crate::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn auth_routes(router: Router<AppState>) -> Router<AppState> {
    router
        .route("/api/v1/auth/login", get(auth::login))
        .route("/api/v1/auth/callback", get(auth::callback))
        .route("/api/v1/auth/logout", post(auth::logout))
}

pub fn account_routes(router: Router<AppState>) -> Router<AppState> {
    router
        .route(
            "/api/v1/account/profile",
            get(account::get_profile).patch(account::update_profile),
        )
        .route("/api/v1/account/sessions", get(account::list_sessions))
        .route(
            "/api/v1/account/sessions/{id}/revoke",
            post(account::revoke_session),
        )
}
