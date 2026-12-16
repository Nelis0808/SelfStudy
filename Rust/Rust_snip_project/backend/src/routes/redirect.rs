//! `GET /{code}`: the whole point of the product. Public (no API key).
//!
//! Look up the code, record the click, send the visitor on to the real URL.

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap};
use axum::response::Redirect;

use crate::error::AppError;
use crate::{db, AppState};

/// Referrer and user agent can be arbitrarily long, and we store them,
/// so cut them to a sane size.
const MAX_HEADER_LEN: usize = 200;

pub async fn follow(
    State(state): State<AppState>,
    Path(code): Path<String>,
    headers: HeaderMap,
) -> Result<Redirect, AppError> {
    let (link_id, target_url) = db::find_target(&state.pool, &code)
        .await?
        .ok_or(AppError::NotFound)?;

    let referrer = header_text(&headers, header::REFERER);
    let user_agent = header_text(&headers, header::USER_AGENT);

    // Analytics must never break the redirect: if saving the click fails,
    // log it and still send the visitor to their destination.
    if let Err(e) = db::record_click(
        &state.pool,
        link_id,
        referrer.as_deref(),
        user_agent.as_deref(),
    )
    .await
    {
        tracing::warn!("could not record click for {code}: {e}");
    }

    // 307 Temporary Redirect, not 301/308 (permanent). Browsers cache permanent
    // redirects, so repeat visits would skip our server and never be counted.
    Ok(Redirect::temporary(&target_url))
}

/// Read a header as text (if present and valid UTF-8), truncated.
fn header_text(headers: &HeaderMap, name: header::HeaderName) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(|text| text.chars().take(MAX_HEADER_LEN).collect())
}
