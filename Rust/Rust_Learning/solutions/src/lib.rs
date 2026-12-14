//! # Solutions
//!
//! Worked solutions for the `exercises` crate. The function signatures and the
//! tests are IDENTICAL to the exercises; only the bodies differ.
//!
//! Try the exercises first! Then compare:
//!
//! ```text
//! cargo test -p solutions
//! ```
//!
//! (`exercises/src/lib.rs` is generated from this file by replacing each
//! solution body with `todo!()` — when you add an exercise, keep both in sync.)

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Exercise 01 — strings & format!            (lesson 01, 07)
// ---------------------------------------------------------------------------
/// Return `"Hello, <name>!"`. For an empty name return `"Hello, stranger!"`.
///
/// Hint: `format!` builds a `String`; `str::is_empty` checks for emptiness.
pub fn greeting(name: &str) -> String {
    // [solution]
    if name.is_empty() {
        "Hello, stranger!".to_string()
    } else {
        format!("Hello, {name}!")
    }
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 02 — numbers and `as`             (lesson 02)
// ---------------------------------------------------------------------------
/// Convert degrees Celsius to Fahrenheit: `f = c * 9/5 + 32`.
///
/// Hint: Rust never converts between int and float implicitly; write `9.0`.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    // [solution]
    celsius * 9.0 / 5.0 + 32.0
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 03 — control flow & match         (lesson 03)
// ---------------------------------------------------------------------------
/// Classic FizzBuzz for a single number: multiples of 3 -> "Fizz", of 5 ->
/// "Buzz", of both -> "FizzBuzz", otherwise the number as text.
///
/// Hint: `match (n % 3, n % 5) { (0, 0) => ..., (0, _) => ..., ... }`
pub fn fizzbuzz(n: u32) -> String {
    // [solution]
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 04 — expressions, no `return`     (lesson 04)
// ---------------------------------------------------------------------------
/// Limit `value` to the inclusive range `lo..=hi` (assume `lo <= hi`).
///
/// Hint: `if` is an expression. Don't use the `return` keyword.
pub fn clamp(value: i32, lo: i32, hi: i32) -> i32 {
    // [solution]
    if value < lo {
        lo
    } else if value > hi {
        hi
    } else {
        value
    }
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 05 — ownership                    (lesson 05)
// ---------------------------------------------------------------------------
/// Take ownership of both strings and return the longer one (`a` on a tie).
/// The other string is dropped when the function ends.
///
/// Hint: compare `a.len() >= b.len()` and return the winner BY VALUE.
pub fn longest_owned(a: String, b: String) -> String {
    // [solution]
    if a.len() >= b.len() { a } else { b }
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 06 — mutable borrowing            (lesson 06)
// ---------------------------------------------------------------------------
/// Swap the first and last elements of the vector IN PLACE.
/// Empty and one-element vectors stay unchanged.
///
/// Hint: `v.swap(i, j)`; guard against `v.len() < 2` first.
// `&mut Vec` on purpose (lesson 06); `&mut [i32]` would also work and is more general.
#[allow(clippy::ptr_arg)]
pub fn swap_first_last(v: &mut Vec<i32>) {
    // [solution]
    if v.len() >= 2 {
        let last = v.len() - 1;
        v.swap(0, last);
    }
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 07 — string slices                (lesson 07)
// ---------------------------------------------------------------------------
/// Count the vowels `a e i o u` (either case) in `text`.
///
/// Hint: `text.chars().filter(|c| ...).count()` and `"aeiou".contains(c)`.
pub fn count_vowels(text: &str) -> usize {
    // [solution]
    text.chars().filter(|c| "aeiouAEIOU".contains(*c)).count()
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 08 — structs & methods            (lesson 08)
// ---------------------------------------------------------------------------
#[derive(Debug, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    /// Create a rectangle.
    pub fn new(width: u32, height: u32) -> Self {
        // [solution]
        Rectangle { width, height }
        // [end]
    }

    /// Area = width * height.
    pub fn area(&self) -> u32 {
        // [solution]
        self.width * self.height
        // [end]
    }

    /// True when width == height.
    pub fn is_square(&self) -> bool {
        // [solution]
        self.width == self.height
        // [end]
    }

    /// Multiply both sides by `factor`, in place (note `&mut self`).
    pub fn scale(&mut self, factor: u32) {
        // [solution]
        self.width *= factor;
        self.height *= factor;
        // [end]
    }
}

// ---------------------------------------------------------------------------
// Exercise 09 — Option                       (lesson 09)
// ---------------------------------------------------------------------------
/// Integer division that returns `None` instead of crashing when `b == 0`.
///
/// Hint: `a.checked_div(b)` does exactly this — but try `match` or `if` first.
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    // [solution]
    if b == 0 { None } else { Some(a / b) }
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 10 — HashMap & the entry API      (lesson 10)
// ---------------------------------------------------------------------------
/// Count how often each word occurs. Words are separated by whitespace and
/// compared case-insensitively ("The" and "the" are the same word).
///
/// Hint: `*map.entry(key).or_insert(0) += 1;`
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    // [solution]
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 11 — Result and `?`               (lesson 11)
// ---------------------------------------------------------------------------
/// Parse a line like `"age=42"` into `("age", 42)`.
///
/// Errors (return `Err(message)`):
///   * no `=` in the line               -> "missing '='"
///   * empty key (e.g. "=5")            -> "empty key"
///   * value is not an integer          -> "invalid number: <value>"
///
/// Hint: `line.split_once('=')` returns `Option<(&str, &str)>`;
/// `.ok_or(...)?` turns an Option into a Result and propagates the error.
pub fn parse_kv(line: &str) -> Result<(String, i32), String> {
    // [solution]
    let (key, value) = line.split_once('=').ok_or("missing '='")?;
    let key = key.trim();
    if key.is_empty() {
        return Err("empty key".to_string());
    }
    let number = value
        .trim()
        .parse::<i32>()
        .map_err(|_| format!("invalid number: {}", value.trim()))?;
    Ok((key.to_string(), number))
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 12 — traits & trait objects       (lesson 12)
// ---------------------------------------------------------------------------
pub trait Area {
    fn area(&self) -> f64;
}

pub struct Square(pub f64);
pub struct Circle(pub f64); // radius

impl Area for Square {
    fn area(&self) -> f64 {
        // [solution]
        self.0 * self.0
        // [end]
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        // [solution]
        std::f64::consts::PI * self.0 * self.0
        // [end]
    }
}

/// Sum the areas of any mix of shapes.
///
/// Hint: iterate over the slice and call `.area()` on each `Box<dyn Area>`;
/// or `shapes.iter().map(|s| s.area()).sum()`.
pub fn total_area(shapes: &[Box<dyn Area>]) -> f64 {
    // [solution]
    shapes.iter().map(|s| s.area()).sum()
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 13 — lifetimes                    (lesson 13)
// ---------------------------------------------------------------------------
/// Return the longest line of `text` (the FIRST one on a tie), or `""` if
/// there are no lines. The result borrows from `text` — hence the lifetime.
///
/// Hint: `text.lines()` + a loop (or `max_by_key` — careful: it returns the
/// LAST maximum on ties).
// The lifetime is written out on purpose (lesson 13); elision would accept it too.
#[allow(clippy::needless_lifetimes)]
pub fn pick_longer_line<'a>(text: &'a str) -> &'a str {
    // [solution]
    let mut best = "";
    for line in text.lines() {
        if line.len() > best.len() {
            best = line;
        }
    }
    best
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 14 — iterators                    (lesson 14)
// ---------------------------------------------------------------------------
/// Sum of the squares of the odd numbers in `v`. Use iterator adaptors only
/// (no `for`, no `mut`).
///
/// Hint: `filter`, `map`, `sum`.
pub fn sum_of_odd_squares(v: &[i32]) -> i32 {
    // [solution]
    v.iter().filter(|n| *n % 2 != 0).map(|n| n * n).sum()
    // [end]
}

// ---------------------------------------------------------------------------
// Exercise 15 — scoped threads               (lesson 17)
// ---------------------------------------------------------------------------
/// Sum `data` using `parts` threads (each thread sums one chunk).
/// `parts == 0` is treated as 1. The result must equal the plain sum.
///
/// Hint: `data.chunks(chunk_size)` and `std::thread::scope(|s| { ... })`;
/// spawn one `s.spawn(|| chunk.iter().sum::<u64>())` per chunk, then `join()`.
pub fn parallel_sum(data: &[u64], parts: usize) -> u64 {
    // [solution]
    if data.is_empty() {
        return 0;
    }
    let parts = parts.max(1);
    let chunk_size = data.len().div_ceil(parts);
    std::thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .map(|chunk| s.spawn(|| chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
    // [end]
}

// ===========================================================================
// TESTS — identical in `exercises` and `solutions`
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex01_greeting() {
        assert_eq!(greeting("Ana"), "Hello, Ana!");
        assert_eq!(greeting(""), "Hello, stranger!");
    }

    #[test]
    fn ex02_celsius_to_fahrenheit() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
        assert!((celsius_to_fahrenheit(-40.0) - -40.0).abs() < 1e-9);
    }

    #[test]
    fn ex03_fizzbuzz() {
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(7), "7");
    }

    #[test]
    fn ex04_clamp() {
        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(-3, 0, 10), 0);
        assert_eq!(clamp(99, 0, 10), 10);
    }

    #[test]
    fn ex05_longest_owned() {
        assert_eq!(longest_owned("abc".into(), "de".into()), "abc");
        assert_eq!(longest_owned("a".into(), "bcd".into()), "bcd");
        assert_eq!(longest_owned("xy".into(), "zw".into()), "xy");
    }

    #[test]
    fn ex06_swap_first_last() {
        let mut v = vec![1, 2, 3, 4];
        swap_first_last(&mut v);
        assert_eq!(v, vec![4, 2, 3, 1]);

        let mut single = vec![7];
        swap_first_last(&mut single);
        assert_eq!(single, vec![7]);

        let mut empty: Vec<i32> = vec![];
        swap_first_last(&mut empty);
        assert!(empty.is_empty());
    }

    #[test]
    fn ex07_count_vowels() {
        assert_eq!(count_vowels("Rust"), 1);
        assert_eq!(count_vowels("AEIOU aeiou"), 10);
        assert_eq!(count_vowels("rhythm"), 0);
    }

    #[test]
    fn ex08_rectangle() {
        let mut r = Rectangle::new(3, 4);
        assert_eq!(r.area(), 12);
        assert!(!r.is_square());
        r.scale(2);
        assert_eq!(r, Rectangle::new(6, 8));
        assert!(Rectangle::new(5, 5).is_square());
    }

    #[test]
    fn ex09_safe_divide() {
        assert_eq!(safe_divide(10, 2), Some(5));
        assert_eq!(safe_divide(7, 0), None);
        assert_eq!(safe_divide(-9, 3), Some(-3));
    }

    #[test]
    fn ex10_word_frequencies() {
        let counts = word_frequencies("The cat and the hat and THE bat");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["and"], 2);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 5);
        assert!(word_frequencies("").is_empty());
    }

    #[test]
    fn ex11_parse_kv() {
        assert_eq!(parse_kv("age=42"), Ok(("age".to_string(), 42)));
        assert_eq!(parse_kv(" x = -7 "), Ok(("x".to_string(), -7)));
        assert_eq!(parse_kv("novalue"), Err("missing '='".to_string()));
        assert_eq!(parse_kv("=5"), Err("empty key".to_string()));
        assert_eq!(parse_kv("n=abc"), Err("invalid number: abc".to_string()));
    }

    #[test]
    fn ex12_traits() {
        assert_eq!(Square(3.0).area(), 9.0);
        assert!((Circle(1.0).area() - std::f64::consts::PI).abs() < 1e-9);
        let shapes: Vec<Box<dyn Area>> = vec![Box::new(Square(2.0)), Box::new(Square(3.0))];
        assert_eq!(total_area(&shapes), 13.0);
        assert_eq!(total_area(&[]), 0.0);
    }

    #[test]
    fn ex13_pick_longer_line() {
        assert_eq!(pick_longer_line("hi\nhello\nhey"), "hello");
        assert_eq!(pick_longer_line("ab\ncd"), "ab");
        assert_eq!(pick_longer_line(""), "");
    }

    #[test]
    fn ex14_sum_of_odd_squares() {
        assert_eq!(sum_of_odd_squares(&[1, 2, 3, 4]), 10); // 1 + 9
        assert_eq!(sum_of_odd_squares(&[2, 4]), 0);
        assert_eq!(sum_of_odd_squares(&[-3, 5]), 34);
        assert_eq!(sum_of_odd_squares(&[]), 0);
    }

    #[test]
    fn ex15_parallel_sum() {
        let data: Vec<u64> = (1..=1000).collect();
        assert_eq!(parallel_sum(&data, 4), 500_500);
        assert_eq!(parallel_sum(&data, 1), 500_500);
        assert_eq!(parallel_sum(&data, 0), 500_500);
        assert_eq!(parallel_sum(&data, 5000), 500_500);
        assert_eq!(parallel_sum(&[], 3), 0);
    }
}
