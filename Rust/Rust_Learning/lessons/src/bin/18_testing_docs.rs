// ============================================================
// Lesson 18 — Testing & documentation
//
// RUN the demo:   cargo run  -p lessons --bin 18_testing_docs
// RUN the tests:  cargo test -p lessons
// Build the docs: cargo doc  -p lessons --no-deps --open
//
// Testing is built into the language and cargo — no framework to install.
//   #[test]         marks a test function (passes unless it panics)
//   #[cfg(test)]    compiles the enclosed module ONLY for `cargo test`
//   assert!, assert_eq!, assert_ne!   the checking macros
//   #[should_panic] the test passes only if the code panics
//
// Where tests live:
//   1. Unit tests    — in the same file, in `mod tests` (can see private items)
//   2. Integration   — in a crate's tests/ folder (public API only);
//                      see project-task-manager/tests/
//   3. Doc tests     — code blocks inside `///` comments (see src/lib.rs)
// ============================================================
use lessons::{checked_divide, is_palindrome};

/// Returns the n-th triangular number (1 + 2 + ... + n).
///
/// Doc tests only run for LIBRARY crates, which is why the doc-tested functions
/// in this lesson live in `src/lib.rs`. Plain `///` comments on binary code
/// still show up in `cargo doc --document-private-items`.
fn triangular(n: u32) -> u32 {
    n * (n + 1) / 2
}

fn parse_percentage(input: &str) -> Result<u8, String> {
    let n: u8 = input
        .trim_end_matches('%')
        .parse()
        .map_err(|_| format!("'{input}' is not a number"))?;
    if n > 100 {
        return Err(format!("{n} is above 100"));
    }
    Ok(n)
}

fn main() {
    println!("triangular(4) = {}", triangular(4));
    println!("palindrome? {}", is_palindrome("Never odd or even"));
    println!("10 / 0 = {:?}", checked_divide(10, 0));
    println!("parse_percentage(\"42%\") = {:?}", parse_percentage("42%"));
    println!("Run `cargo test -p lessons` to execute the tests below.");
}

#[cfg(test)]
mod tests {
    // `use super::*` imports everything from the parent module, including PRIVATE items.
    use super::*;

    #[test]
    fn triangular_numbers() {
        assert_eq!(triangular(1), 1);
        assert_eq!(triangular(4), 10);
        // The last argument is a custom failure message:
        assert_eq!(triangular(10), 55, "triangular(10) should be 55");
    }

    #[test]
    fn percentage_accepts_valid_input() {
        assert_eq!(parse_percentage("42%"), Ok(42));
        assert_eq!(parse_percentage("100"), Ok(100));
    }

    #[test]
    fn percentage_rejects_bad_input() {
        assert!(parse_percentage("abc").is_err());
        assert!(parse_percentage("101%").is_err());
        assert_ne!(parse_percentage("5"), Ok(6));
    }

    // Tests can return Result so you can use `?` inside them.
    #[test]
    fn percentage_with_question_mark() -> Result<(), String> {
        let n = parse_percentage("7%")?;
        assert_eq!(n, 7);
        Ok(())
    }

    #[test]
    #[should_panic(expected = "with overflow")]
    fn overflow_panics_in_debug_builds() {
        // Debug builds (the default for `cargo test`) check arithmetic overflow.
        let _ = triangular(u32::MAX);
    }

    // Skip slow tests by default; run them with `cargo test -- --ignored`.
    #[test]
    #[ignore = "example of an ignored test"]
    fn slow_test() {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

// TRY THIS
//   1. `cargo test -p lessons`            — all tests, including doc tests
//   2. `cargo test -p lessons triangular` — only tests whose name contains "triangular"
//   3. `cargo test -p lessons -- --nocapture` — show println! output of passing tests
//   4. Break an assertion on purpose and read the left/right diff in the failure.
//
// EXERCISE
//   Write unit tests for `fn reverse_words(s: &str) -> String` BEFORE writing
//   the function (test-driven development), then make them pass.
//
// DONE with the lessons! Next: the `exercises` crate (cargo test -p exercises),
// then build project-task-manager/ and read how it ties everything together.
