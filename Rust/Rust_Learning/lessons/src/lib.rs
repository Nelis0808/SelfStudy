//! # Lessons library
//!
//! A tiny library crate used by lesson 18 to demonstrate **documentation
//! comments** and **doc tests**. Lines starting with `//!` document the
//! enclosing item (here: the whole crate); lines starting with `///` document
//! the item that follows.
//!
//! Generate and open the HTML docs with:
//!
//! ```text
//! cargo doc -p lessons --no-deps --open
//! ```

/// Returns `true` if `text` reads the same forwards and backwards,
/// ignoring case and any character that is not a letter or digit.
///
/// # Examples
///
/// Code blocks in doc comments are COMPILED AND RUN by `cargo test`, so your
/// documentation can never silently go out of date:
///
/// ```
/// use lessons::is_palindrome;
///
/// assert!(is_palindrome("A man, a plan, a canal: Panama"));
/// assert!(!is_palindrome("Rust"));
/// ```
pub fn is_palindrome(text: &str) -> bool {
    let cleaned: Vec<char> = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    cleaned.iter().eq(cleaned.iter().rev())
}

/// Divides `a` by `b`, returning `None` when `b` is zero.
///
/// # Examples
///
/// ```
/// use lessons::checked_divide;
///
/// assert_eq!(checked_divide(10, 2), Some(5));
/// assert_eq!(checked_divide(1, 0), None);
/// ```
///
/// # Panics
///
/// This function never panics. (Documenting a `# Panics` section is the
/// convention for functions that DO.)
pub fn checked_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palindromes_ignore_punctuation_and_case() {
        assert!(is_palindrome("Was it a car or a cat I saw?"));
    }

    #[test]
    fn empty_string_is_a_palindrome() {
        assert!(is_palindrome(""));
    }
}
