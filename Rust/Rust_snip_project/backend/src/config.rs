//! Settings read from environment variables (see `.env.example`).
//!
//! Reading config once at startup, into a plain struct, keeps the rest of the
//! code free of `std::env` calls and makes it easy to build a test config.

use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    /// Where the SQLite file lives, e.g. `sqlite://snip.db`.
    pub database_url: String,
    /// Address the server listens on, e.g. `0.0.0.0:3000`.
    pub bind_addr: String,
    /// Secret that clients must send in the `x-api-key` header to manage links.
    pub api_key: String,
    /// Public address of this server. Used to build the `short_url` in responses.
    pub base_url: String,
    /// The website allowed to call the API from a browser (CORS).
    pub allowed_origin: String,
    /// Max requests per client IP per minute.
    pub rate_limit_per_minute: u32,
    /// If true, take the client IP from the `x-forwarded-for` header.
    /// Only enable this behind a reverse proxy you control, otherwise clients can fake it.
    pub trust_proxy: bool,
}

impl Config {
    /// Build a config from environment variables.
    /// `API_KEY` is required: failing fast at startup beats running unprotected.
    pub fn from_env() -> Result<Self, String> {
        let api_key = env::var("API_KEY").map_err(|_| "API_KEY must be set".to_string())?;
        if api_key.len() < 8 {
            return Err("API_KEY must be at least 8 characters".to_string());
        }

        Ok(Self {
            database_url: env_or("DATABASE_URL", "sqlite://snip.db"),
            bind_addr: env_or("BIND_ADDR", "0.0.0.0:3000"),
            api_key,
            base_url: env_or("BASE_URL", "http://localhost:3000"),
            allowed_origin: env_or("ALLOWED_ORIGIN", "http://localhost:5173"),
            rate_limit_per_minute: env_or("RATE_LIMIT_PER_MINUTE", "120")
                .parse()
                .map_err(|_| "RATE_LIMIT_PER_MINUTE must be a number".to_string())?,
            trust_proxy: env_or("TRUST_PROXY", "false") == "true",
        })
    }

    /// A ready-made config for tests, so they never touch real environment variables.
    pub fn for_tests() -> Self {
        Self {
            database_url: "sqlite::memory:".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            api_key: "test-api-key".to_string(),
            base_url: "http://short.test".to_string(),
            allowed_origin: "http://localhost:5173".to_string(),
            rate_limit_per_minute: 1000,
            trust_proxy: false,
        }
    }
}

/// Read an env var, or fall back to a default if it is not set.
fn env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}
