//! `GET /health`: "is the server up?" Used by Docker and load balancers.

use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::AppState;

pub async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    // A trivial query proves the database connection works too.
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    Ok(Json(json!({ "status": "ok" })))
}
