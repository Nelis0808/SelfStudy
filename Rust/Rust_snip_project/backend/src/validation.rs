//! Input validation and short-code generation.
//!
//! These are plain functions with no database or HTTP, so they are trivial to unit test.
//! Rule of thumb: never trust anything that comes from the network.

use rand::Rng;
use url::Url;

use crate::error::AppError;

const MAX_URL_LEN: usize = 2048;
const MIN_CODE_LEN: usize = 3;
const MAX_CODE_LEN: usize = 32;
const GENERATED_CODE_LEN: usize = 7;
const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

/// Codes that would clash with our own routes (`/api/...`, `/health`).
const RESERVED_CODES: &[&str] = &["api", "health", "admin", "static", "assets"];

/// Check that `input` is a valid http(s) URL and return it in normalised form.
pub fn validate_url(input: &str) -> Result<String, AppError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(AppError::Validation("url must not be empty".into()));
    }
    if input.len() > MAX_URL_LEN {
        return Err(AppError::Validation(format!(
            "url must be at most {MAX_URL_LEN} characters"
        )));
    }

    let parsed =
        Url::parse(input).map_err(|_| AppError::Validation("url is not a valid URL".into()))?;

    // Only allow http and https. Without this, someone could shorten
    // `javascript:alert(1)` or `file:///etc/passwd` and the redirect would run it.
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(AppError::Validation(
            "url must start with http:// or https://".into(),
        ));
    }
    if parsed.host_str().is_none() {
        return Err(AppError::Validation("url must contain a host".into()));
    }

    Ok(parsed.to_string())
}

/// Check a user-chosen short code: 3-32 chars of letters, digits, `-` or `_`.
pub fn validate_code(code: &str) -> Result<(), AppError> {
    let len = code.chars().count();
    if !(MIN_CODE_LEN..=MAX_CODE_LEN).contains(&len) {
        return Err(AppError::Validation(format!(
            "custom_code must be {MIN_CODE_LEN}-{MAX_CODE_LEN} characters"
        )));
    }
    if !code
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::Validation(
            "custom_code may only contain letters, digits, '-' and '_'".into(),
        ));
    }
    if RESERVED_CODES.contains(&code.to_ascii_lowercase().as_str()) {
        return Err(AppError::Validation("that custom_code is reserved".into()));
    }
    Ok(())
}

/// Make a random 7-character code like `aZ3kQ9x`.
/// 62^7 is about 3.5 trillion combinations, so collisions are very rare,
/// and the database UNIQUE constraint catches the ones that do happen.
pub fn generate_code() -> String {
    let mut rng = rand::rng();
    (0..GENERATED_CODE_LEN)
        .map(|_| ALPHABET[rng.random_range(0..ALPHABET.len())] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_urls() {
        assert_eq!(
            validate_url("https://example.com").unwrap(),
            "https://example.com/"
        );
        assert!(validate_url("  http://example.com/a?b=1  ").is_ok());
    }

    #[test]
    fn rejects_bad_urls() {
        assert!(validate_url("").is_err());
        assert!(validate_url("not a url").is_err());
        assert!(validate_url("javascript:alert(1)").is_err());
        assert!(validate_url("file:///etc/passwd").is_err());
        assert!(validate_url(&format!("https://example.com/{}", "a".repeat(3000))).is_err());
    }

    #[test]
    fn validates_codes() {
        assert!(validate_code("my-link_1").is_ok());
        assert!(validate_code("ab").is_err()); // too short
        assert!(validate_code(&"a".repeat(33)).is_err()); // too long
        assert!(validate_code("has space").is_err());
        assert!(validate_code("api").is_err()); // reserved
        assert!(validate_code("API").is_err()); // reserved, case-insensitive
    }

    #[test]
    fn generated_codes_are_valid_and_vary() {
        let a = generate_code();
        let b = generate_code();
        assert_eq!(a.len(), 7);
        assert!(validate_code(&a).is_ok());
        assert_ne!(a, b);
    }
}
