//! Data shapes. Some are rows read from the database (`FromRow`),
//! some are JSON sent to the client (`Serialize`).

use serde::Serialize;
use sqlx::FromRow;

/// A short link as stored in the database, plus its number of clicks.
#[derive(Debug, Clone, FromRow)]
pub struct Link {
    pub id: i64,
    pub code: String,
    pub target_url: String,
    pub created_at: String,
    pub click_count: i64,
}

/// What the API returns for a link. It adds the full `short_url`
/// and hides the internal database `id`.
#[derive(Debug, Serialize)]
pub struct LinkView {
    pub code: String,
    pub short_url: String,
    pub target_url: String,
    pub created_at: String,
    pub click_count: i64,
}

impl LinkView {
    pub fn new(link: Link, base_url: &str) -> Self {
        Self {
            short_url: format!("{}/{}", base_url.trim_end_matches('/'), link.code),
            code: link.code,
            target_url: link.target_url,
            created_at: link.created_at,
            click_count: link.click_count,
        }
    }
}

/// Clicks on one calendar day (UTC).
#[derive(Debug, Serialize, FromRow)]
pub struct DayCount {
    pub day: String,
    pub clicks: i64,
}

/// Clicks coming from one referrer (the website the visitor came from).
#[derive(Debug, Serialize, FromRow)]
pub struct ReferrerCount {
    pub referrer: String,
    pub clicks: i64,
}

/// Everything the dashboard needs for one link.
#[derive(Debug, Serialize)]
pub struct Stats {
    pub code: String,
    pub total_clicks: i64,
    pub clicks_by_day: Vec<DayCount>,
    pub top_referrers: Vec<ReferrerCount>,
}
