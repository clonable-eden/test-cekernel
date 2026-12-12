use std::fmt::Display;

use laravel::prelude::*;
use serde::Serialize;

/// JSON error response body: `{ "error": "message" }`.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

/// Application-level error type that renders as a JSON error response.
#[derive(Debug)]
pub enum AppError {
    /// 404 Not Found — resource does not exist.
    NotFound(String),
    /// 400 Bad Request — invalid input from client.
    BadRequest(String),
    /// 500 Internal Server Error — unexpected server-side failure.
    /// The inner string is logged via tracing but NOT exposed to the client.
    Internal(String),
}

impl AppError {
    pub fn not_found() -> Self {
        Self::NotFound("not found".to_string())
    }

    pub fn bad_request(error: impl Display) -> Self {
        Self::BadRequest(error.to_string())
    }

    /// Logs the failure with `message` and hides its detail from the client.
    pub fn internal<E: Display>(message: &'static str) -> impl FnOnce(E) -> Self {
        move |error| {
            tracing::error!(error = %error, "{message}");
            Self::Internal(error.to_string())
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(message) => (StatusCode::NOT_FOUND, message),
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal server error".to_string(),
            ),
        };
        (status, Json(ErrorResponse { error: message })).into_response()
    }
}
