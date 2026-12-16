//! CRUD for links: create, list, get one, delete. All of these require the API key.
//!
//! A handler is an `async fn` whose *arguments* are "extractors": axum looks at
//! each argument's type and fills it from the request (JSON body, URL part,
//! shared state...). Its return value is turned into the HTTP response.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::LinkView;
use crate::validation::{generate_code, validate_code, validate_url};
use crate::{db, AppState};

/// The JSON body for `POST /api/links`.
#[derive(Debug, Deserialize)]
pub struct CreateLink {
    pub url: String,
    /// Optional vanity code. If missing we generate a random one.
    pub custom_code: Option<String>,
}

/// How many random codes we try before giving up (collisions are extremely rare).
const MAX_CODE_ATTEMPTS: usize = 5;

/// `POST /api/links` -> 201 Created with the new link.
pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateLink>,
) -> Result<(StatusCode, Json<LinkView>), AppError> {
    let target_url = validate_url(&body.url)?;

    let link = match body.custom_code {
        // The user chose a code: validate it. If taken, the DB says Conflict (409).
        Some(code) => {
            validate_code(&code)?;
            db::insert_link(&state.pool, &code, &target_url).await?
        }
        // No code given: generate one. On the (rare) collision, try another.
        None => {
            let mut created = None;
            for _ in 0..MAX_CODE_ATTEMPTS {
                match db::insert_link(&state.pool, &generate_code(), &target_url).await {
                    Ok(link) => {
                        created = Some(link);
                        break;
                    }
                    Err(AppError::Conflict) => continue,
                    Err(other) => return Err(other),
                }
            }
            created.ok_or(AppError::CodeExhausted)?
        }
    };

    let view = LinkView::new(link, &state.config.base_url);
    Ok((StatusCode::CREATED, Json(view)))
}

/// `GET /api/links` -> all links, newest first.
pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<LinkView>>, AppError> {
    let links = db::list_links(&state.pool).await?;
    let views = links
        .into_iter()
        .map(|link| LinkView::new(link, &state.config.base_url))
        .collect();
    Ok(Json(views))
}

/// `GET /api/links/{code}` -> one link or 404.
pub async fn get_one(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<LinkView>, AppError> {
    let link = db::get_link(&state.pool, &code)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(LinkView::new(link, &state.config.base_url)))
}

/// `DELETE /api/links/{code}` -> 204 No Content, or 404.
pub async fn delete(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<StatusCode, AppError> {
    if db::delete_link(&state.pool, &code).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound)
    }
}
