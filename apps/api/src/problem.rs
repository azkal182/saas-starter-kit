use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub title: &'static str,
    pub status: u16,
    pub detail: String,
    pub instance: String,
    pub correlation_id: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<FieldError>,
}

pub fn problem_response(
    status: StatusCode,
    kind: &'static str,
    title: &'static str,
    detail: impl Into<String>,
    instance: impl Into<String>,
) -> Response {
    problem_response_with_errors(status, kind, title, detail, instance, Vec::new())
}

pub fn problem_response_with_errors(
    status: StatusCode,
    kind: &'static str,
    title: &'static str,
    detail: impl Into<String>,
    instance: impl Into<String>,
    errors: Vec<FieldError>,
) -> Response {
    let body = ProblemDetails {
        kind,
        title,
        status: status.as_u16(),
        detail: detail.into(),
        instance: instance.into(),
        correlation_id: uuid::Uuid::now_v7().to_string(),
        errors,
    };
    let mut response = (status, Json(body)).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response
}
