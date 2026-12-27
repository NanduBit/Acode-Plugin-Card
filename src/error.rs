use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    NotFound(String),
    PaymentRequired(String),
    RateLimited(String),
    Upstream { status: StatusCode, message: String },
    Network(String),
    Parse(String),
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
    code: &'a str,
    status: u16,
}

impl ApiError {
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    pub fn payment_required(msg: impl Into<String>) -> Self {
        Self::PaymentRequired(msg.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, "bad_request", m),
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, "not_found", m),
            ApiError::PaymentRequired(m) => {
                (StatusCode::PAYMENT_REQUIRED, "paid_plugin_required", m)
            }
            ApiError::RateLimited(m) => (StatusCode::TOO_MANY_REQUESTS, "rate_limited", m),
            ApiError::Upstream { status, message } => {
                let code = match status {
                    StatusCode::NOT_FOUND => "not_found",
                    StatusCode::FORBIDDEN => "forbidden",
                    StatusCode::UNAUTHORIZED => "unauthorized",
                    StatusCode::TOO_MANY_REQUESTS => "rate_limited",
                    _ => "upstream_error",
                };
                (status, code, message)
            }
            ApiError::Network(m) => (StatusCode::BAD_GATEWAY, "upstream_unreachable", m),
            ApiError::Parse(m) => (StatusCode::BAD_GATEWAY, "upstream_invalid_payload", m),
        };

        let body = ErrorBody {
            error: &message,
            code,
            status: status.as_u16(),
        };

        (status, Json(body)).into_response()
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            ApiError::Network(format!("Upstream request timed out: {err}"))
        } else if err.is_decode() {
            ApiError::Parse(format!("Failed to decode upstream response: {err}"))
        } else {
            ApiError::Network(format!("Upstream request failed: {err}"))
        }
    }
}
