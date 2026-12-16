//! Middleware: code that runs *before* a handler and may stop the request early.

pub mod auth;
pub mod rate_limit;
