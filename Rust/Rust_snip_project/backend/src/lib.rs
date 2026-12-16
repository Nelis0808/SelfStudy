//! Snip backend: a link shortener with click analytics.
//!
//! The crate is split into a *library* (this file) and a thin *binary*
//! (`main.rs`). Integration tests can then build the exact same `Router` the
//! real server uses, without starting a network listener.
//!
//! Request flow:  rate limit -> (API-key check, for /api only) -> handler -> db

pub mod config;
pub mod db;
pub mod error;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod validation;

use std::sync::Arc;
use std::time::Duration;

use axum::http::{header, HeaderName, HeaderValue, Method};
use axum::routing::get;
use axum::{middleware as axum_middleware, Router};
use sqlx::SqlitePool;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::config::Config;
use crate::middleware::rate_limit::RateLimiter;

/// Everything handlers need, shared across all requests.
/// `Clone` is cheap: the pool and the limiter are internally reference-counted,
/// and the config sits behind an `Arc`.
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Arc<Config>,
    pub limiter: RateLimiter,
}

impl AppState {
    pub fn new(pool: SqlitePool, config: Config) -> Self {
        let limiter = RateLimiter::new(config.rate_limit_per_minute, Duration::from_secs(60));
        Self {
            pool,
            config: Arc::new(config),
            limiter,
        }
    }
}

/// Assemble all routes and middleware into one `Router`.
pub fn build_app(state: AppState) -> Router {
    // Routes that manage links: every one of them needs the API key.
    let api = Router::new()
        .route(
            "/links",
            get(routes::links::list).post(routes::links::create),
        )
        .route(
            "/links/{code}",
            get(routes::links::get_one).delete(routes::links::delete),
        )
        .route("/links/{code}/stats", get(routes::stats::get_stats))
        .route_layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::auth::require_api_key,
        ));

    Router::new()
        .route("/health", get(routes::health::health))
        // `/{code}` is a catch-all for short links. axum always prefers the more
        // specific routes ("/health", "/api/...") over this one.
        .route("/{code}", get(routes::redirect::follow))
        .nest("/api", api)
        // Layers wrap everything above. The LAST one added runs FIRST on a request.
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::rate_limit::limit,
        ))
        .layer(cors_layer(&state.config))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// CORS: lets the browser app (a different origin in development) call this API.
fn cors_layer(config: &Config) -> CorsLayer {
    let origin = config
        .allowed_origin
        .parse::<HeaderValue>()
        .expect("ALLOWED_ORIGIN must be a valid header value");

    CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, HeaderName::from_static("x-api-key")])
}
