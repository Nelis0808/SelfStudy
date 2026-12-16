//! All database access lives here, and nowhere else.
//!
//! Handlers never write SQL; they call these functions. That keeps the SQL easy
//! to find and review. We use sqlx's runtime-checked queries (`query_as`) with
//! `?` placeholders, so user input is always passed as a *parameter* and never
//! pasted into the SQL text. That is what prevents SQL injection.

use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::models::{DayCount, Link, ReferrerCount, Stats};

/// The columns of a link plus its click count, reused by several queries.
const LINK_SELECT: &str = "SELECT l.id, l.code, l.target_url, l.created_at, \
     (SELECT COUNT(*) FROM clicks c WHERE c.link_id = l.id) AS click_count \
     FROM links l";

/// Open (and create if missing) the SQLite database, then apply migrations.
pub async fn connect(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true); // needed for ON DELETE CASCADE

    // An in-memory database exists per *connection*, so tests must use exactly one.
    let max_connections = if database_url.contains(":memory:") {
        1
    } else {
        5
    };

    let pool = SqlitePoolOptions::new()
        .max_connections(max_connections)
        .connect_with(options)
        .await?;

    // `migrate!` embeds the files from ./migrations into the binary at compile time.
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Insert a link. A duplicate code becomes `AppError::Conflict`.
pub async fn insert_link(
    pool: &SqlitePool,
    code: &str,
    target_url: &str,
) -> Result<Link, AppError> {
    let result = sqlx::query("INSERT INTO links (code, target_url) VALUES (?, ?)")
        .bind(code)
        .bind(target_url)
        .execute(pool)
        .await;

    match result {
        Ok(_) => get_link(pool, code).await?.ok_or(AppError::NotFound),
        // The UNIQUE constraint on `code` fired: someone already has this code.
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => Err(AppError::Conflict),
        Err(e) => Err(e.into()),
    }
}

pub async fn list_links(pool: &SqlitePool) -> Result<Vec<Link>, sqlx::Error> {
    sqlx::query_as::<_, Link>(&format!("{LINK_SELECT} ORDER BY l.id DESC"))
        .fetch_all(pool)
        .await
}

pub async fn get_link(pool: &SqlitePool, code: &str) -> Result<Option<Link>, sqlx::Error> {
    sqlx::query_as::<_, Link>(&format!("{LINK_SELECT} WHERE l.code = ?"))
        .bind(code)
        .fetch_optional(pool)
        .await
}

/// Returns `true` if a link was deleted. Its clicks go with it (CASCADE).
pub async fn delete_link(pool: &SqlitePool, code: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM links WHERE code = ?")
        .bind(code)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// The hot path: look up where a code points. Returns `(link_id, target_url)`.
pub async fn find_target(
    pool: &SqlitePool,
    code: &str,
) -> Result<Option<(i64, String)>, sqlx::Error> {
    sqlx::query_as::<_, (i64, String)>("SELECT id, target_url FROM links WHERE code = ?")
        .bind(code)
        .fetch_optional(pool)
        .await
}

/// Record one visit.
pub async fn record_click(
    pool: &SqlitePool,
    link_id: i64,
    referrer: Option<&str>,
    user_agent: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO clicks (link_id, referrer, user_agent) VALUES (?, ?, ?)")
        .bind(link_id)
        .bind(referrer)
        .bind(user_agent)
        .execute(pool)
        .await?;
    Ok(())
}

/// Aggregate statistics for one link, or `None` if the link does not exist.
pub async fn stats_for(pool: &SqlitePool, code: &str) -> Result<Option<Stats>, sqlx::Error> {
    let Some(link) = get_link(pool, code).await? else {
        return Ok(None);
    };

    // GROUP BY collapses many click rows into one row per day.
    let clicks_by_day = sqlx::query_as::<_, DayCount>(
        "SELECT date(clicked_at) AS day, COUNT(*) AS clicks \
         FROM clicks \
         WHERE link_id = ? AND clicked_at >= datetime('now', '-14 days') \
         GROUP BY day ORDER BY day",
    )
    .bind(link.id)
    .fetch_all(pool)
    .await?;

    let top_referrers = sqlx::query_as::<_, ReferrerCount>(
        "SELECT COALESCE(referrer, '(direct)') AS referrer, COUNT(*) AS clicks \
         FROM clicks WHERE link_id = ? \
         GROUP BY referrer ORDER BY clicks DESC LIMIT 5",
    )
    .bind(link.id)
    .fetch_all(pool)
    .await?;

    Ok(Some(Stats {
        code: link.code,
        total_clicks: link.click_count,
        clicks_by_day,
        top_referrers,
    }))
}
