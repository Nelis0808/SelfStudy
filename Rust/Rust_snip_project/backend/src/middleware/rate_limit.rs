//! A small hand-written rate limiter: "at most N requests per minute per client".
//!
//! Algorithm: *fixed window counter*. For every client we remember when their
//! current window started and how many requests they made in it. When the window
//! is over, the counter resets. It is simple and good enough for a single server.
//! (Its known weakness: a client can burst 2N requests around a window boundary.)
//! For several servers you would keep the counters in Redis instead of memory.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::error::AppError;
use crate::AppState;

/// Cloning a `RateLimiter` is cheap: all clones share the same `Arc<Mutex<..>>`.
/// (Rust lessons 16 and 17: `Arc` shares ownership, `Mutex` guards the data.)
#[derive(Clone)]
pub struct RateLimiter {
    /// client key -> (when the window started, requests seen in it)
    windows: Arc<Mutex<HashMap<String, (Instant, u32)>>>,
    limit: u32,
    window: Duration,
}

impl RateLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self {
            windows: Arc::new(Mutex::new(HashMap::new())),
            limit,
            window,
        }
    }

    /// Count one request for `key`. Returns `true` if it is allowed.
    pub fn check(&self, key: &str) -> bool {
        let now = Instant::now();
        // The lock is held only for these few lines and never across an `.await`.
        let mut windows = self.windows.lock().expect("rate limiter lock poisoned");

        // Stop the map from growing forever: drop clients whose window has ended.
        if windows.len() > 10_000 {
            windows.retain(|_, (start, _)| now.duration_since(*start) < self.window);
        }

        let entry = windows.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= self.window {
            *entry = (now, 0); // new window
        }
        entry.1 += 1;
        entry.1 <= self.limit
    }
}

pub async fn limit(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let key = client_key(&request, state.config.trust_proxy);
    if state.limiter.check(&key) {
        Ok(next.run(request).await)
    } else {
        Err(AppError::RateLimited)
    }
}

/// Work out who is calling: the proxy-provided address if we trust the proxy,
/// otherwise the address of the TCP connection.
fn client_key(request: &Request, trust_proxy: bool) -> String {
    if trust_proxy {
        if let Some(forwarded) = request
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
        {
            // The header can be "client, proxy1, proxy2". The first one is the client.
            if let Some(first) = forwarded.split(',').next() {
                return first.trim().to_string();
            }
        }
    }

    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string()) // e.g. in tests, there is no real socket
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_after_limit_per_client() {
        let limiter = RateLimiter::new(2, Duration::from_secs(60));
        assert!(limiter.check("a"));
        assert!(limiter.check("a"));
        assert!(!limiter.check("a")); // third request in the window
        assert!(limiter.check("b")); // another client is unaffected
    }

    #[test]
    fn window_resets() {
        let limiter = RateLimiter::new(1, Duration::from_millis(30));
        assert!(limiter.check("a"));
        assert!(!limiter.check("a"));
        std::thread::sleep(Duration::from_millis(50));
        assert!(limiter.check("a"));
    }
}
