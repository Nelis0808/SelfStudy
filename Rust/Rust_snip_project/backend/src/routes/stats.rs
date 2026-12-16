//! `GET /api/links/{code}/stats`: numbers for the dashboard chart.

use axum::extract::{Path, State};
use axum::Json;

use crate::error::AppError;
use crate::models::Stats;
use crate::{db, AppState};

pub async fn get_stats(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<Stats>, AppError> {
    let stats = db::stats_for(&state.pool, &code)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(stats))
}
