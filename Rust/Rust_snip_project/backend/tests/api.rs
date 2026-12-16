//! Integration tests: send real HTTP requests into the real app, with a fresh
//! in-memory database per test. No network port is opened.
//!
//! Pattern: `app.clone().oneshot(request)` sends one request and gives back the response.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use snip::config::Config;
use snip::{build_app, db, AppState};
use tower::ServiceExt;

const KEY: &str = "test-api-key";

/// A fresh app with an empty in-memory database.
async fn test_app() -> Router {
    test_app_with(Config::for_tests()).await
}

async fn test_app_with(config: Config) -> Router {
    let pool = db::connect(&config.database_url).await.unwrap();
    build_app(AppState::new(pool, config))
}

/// Send a request; return the status and the body parsed as JSON (Null if empty).
async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    key: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, _, json) = send_full(app, method, uri, key, body).await;
    (status, json)
}

async fn send_full(
    app: &Router,
    method: Method,
    uri: &str,
    key: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(key) = key {
        builder = builder.header("x-api-key", key);
    }
    let request = match body {
        Some(json) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };

    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, json)
}

#[tokio::test]
async fn health_is_public_and_ok() {
    let app = test_app().await;
    let (status, body) = send(&app, Method::GET, "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn api_requires_the_api_key() {
    let app = test_app().await;
    let (status, _) = send(&app, Method::GET, "/api/links", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send(&app, Method::GET, "/api/links", Some("wrong-key"), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send(&app, Method::GET, "/api/links", Some(KEY), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn create_redirect_and_stats_flow() {
    let app = test_app().await;

    // 1. Create a link with a custom code.
    let (status, link) = send(
        &app,
        Method::POST,
        "/api/links",
        Some(KEY),
        Some(json!({ "url": "https://example.com/page", "custom_code": "demo" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(link["code"], "demo");
    assert_eq!(link["short_url"], "http://short.test/demo");
    assert_eq!(link["click_count"], 0);

    // 2. Visit the short link (public, no key): expect a redirect.
    let (status, headers, _) = send_full(&app, Method::GET, "/demo", None, None).await;
    assert_eq!(status, StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(headers[header::LOCATION], "https://example.com/page");

    // 3. The click was counted.
    let (status, stats) = send(&app, Method::GET, "/api/links/demo/stats", Some(KEY), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stats["total_clicks"], 1);
    assert_eq!(stats["clicks_by_day"][0]["clicks"], 1);
    assert_eq!(stats["top_referrers"][0]["referrer"], "(direct)");
}

#[tokio::test]
async fn create_without_code_generates_one() {
    let app = test_app().await;
    let (status, link) = send(
        &app,
        Method::POST,
        "/api/links",
        Some(KEY),
        Some(json!({ "url": "https://example.com" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(link["code"].as_str().unwrap().len(), 7);
}

#[tokio::test]
async fn rejects_invalid_input() {
    let app = test_app().await;

    for bad in [
        json!({ "url": "not a url" }),
        json!({ "url": "javascript:alert(1)" }),
        json!({ "url": "https://example.com", "custom_code": "api" }),
        json!({ "url": "https://example.com", "custom_code": "no spaces!" }),
    ] {
        let (status, body) = send(&app, Method::POST, "/api/links", Some(KEY), Some(bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body["error"].is_string());
    }
}

#[tokio::test]
async fn duplicate_custom_code_is_a_conflict() {
    let app = test_app().await;
    let body = json!({ "url": "https://example.com", "custom_code": "taken" });

    let (first, _) = send(
        &app,
        Method::POST,
        "/api/links",
        Some(KEY),
        Some(body.clone()),
    )
    .await;
    let (second, _) = send(&app, Method::POST, "/api/links", Some(KEY), Some(body)).await;
    assert_eq!(first, StatusCode::CREATED);
    assert_eq!(second, StatusCode::CONFLICT);
}

#[tokio::test]
async fn unknown_code_is_404() {
    let app = test_app().await;
    let (status, _) = send(&app, Method::GET, "/doesnotexist", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_removes_link_and_its_clicks() {
    let app = test_app().await;
    send(
        &app,
        Method::POST,
        "/api/links",
        Some(KEY),
        Some(json!({ "url": "https://example.com", "custom_code": "gone" })),
    )
    .await;
    send(&app, Method::GET, "/gone", None, None).await; // one click

    let (status, _) = send(&app, Method::DELETE, "/api/links/gone", Some(KEY), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = send(&app, Method::GET, "/gone", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(&app, Method::DELETE, "/api/links/gone", Some(KEY), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn list_returns_links_with_click_counts() {
    let app = test_app().await;
    for code in ["aaa", "bbb"] {
        send(
            &app,
            Method::POST,
            "/api/links",
            Some(KEY),
            Some(json!({ "url": "https://example.com", "custom_code": code })),
        )
        .await;
    }
    send(&app, Method::GET, "/bbb", None, None).await;

    let (_, list) = send(&app, Method::GET, "/api/links", Some(KEY), None).await;
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["code"], "bbb"); // newest first
    assert_eq!(list[0]["click_count"], 1);
    assert_eq!(list[1]["click_count"], 0);
}

#[tokio::test]
async fn rate_limit_returns_429() {
    let mut config = Config::for_tests();
    config.rate_limit_per_minute = 3;
    let app = test_app_with(config).await;

    for _ in 0..3 {
        let (status, _) = send(&app, Method::GET, "/health", None, None).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, _) = send(&app, Method::GET, "/health", None, None).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}
