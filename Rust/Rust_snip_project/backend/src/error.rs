//! One error type for the whole app.
//!
//! Every handler returns `Result<_, AppError>`. Thanks to `IntoResponse`, axum
//! turns an `Err(AppError::NotFound)` into a proper HTTP response by itself,
//! so handlers can use `?` and stay short. (Compare: Rust lesson 11.)

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// The client sent something invalid (bad URL, bad code...). -> 422
    #[error("{0}")]
    Validation(String),

    /// No link with that code. -> 404
    #[error("link not found")]
    NotFound,

    /// The requested custom code is already used. -> 409
    #[error("that short code is already taken")]
    Conflict,

    /// Missing or wrong API key. -> 401
    #[error("missing or invalid API key")]
    Unauthorized,

    /// Client made too many requests. -> 429
    #[error("too many requests, slow down")]
    RateLimited,

    /// We failed to find a free random code after several tries. -> 500
    #[error("could not generate a unique code, try again")]
    CodeExhausted,

    /// Any database failure. `#[from]` lets `?` convert sqlx errors automatically. -> 500
    #[error("database error")]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Conflict => StatusCode::CONFLICT,
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            AppError::CodeExhausted | AppError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        // Never leak internal details (SQL errors etc.) to the client: log them,
        // and send only the generic message from `#[error(...)]` above.
        if let AppError::Database(e) = &self {
            tracing::error!("database error: {e}");
        }

        (status, Json(json!({ "error": self.to_string() }))).into_response()
    }
}
