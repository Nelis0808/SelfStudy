// ============================================================
// Lesson 11 — Error handling
//
// RUN: cargo run -p lessons --bin 11_error_handling
//
// New idea #5: NO EXCEPTIONS. A function that can fail says so in its return
// type: `Result<T, E>` — either `Ok(T)` (success) or `Err(E)` (failure).
// You can't forget to handle it: ignoring a Result gives a compiler warning,
// and you can't get at the T without dealing with the E.
//
//   panic!   -> a bug / impossible state; unwinds and kills the thread.
//   Result   -> an EXPECTED failure (bad input, missing file, network down).
// ============================================================
use std::collections::HashMap;
use std::fmt;
use std::num::ParseIntError;

// ---------- a custom error type ----------
#[derive(Debug)]
enum ConfigError {
    MissingKey(String),
    BadNumber { key: String, source: ParseIntError },
    OutOfRange { key: String, value: i64 },
}

// Display is what users see; Debug is for developers.
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingKey(k) => write!(f, "missing key '{k}'"),
            ConfigError::BadNumber { key, source } => {
                write!(f, "key '{key}' is not a number: {source}")
            }
            ConfigError::OutOfRange { key, value } => {
                write!(f, "key '{key}' has value {value}, which is out of range")
            }
        }
    }
}

// Implementing the standard Error trait lets the error work with other libraries.
impl std::error::Error for ConfigError {}

// ---------- the `?` operator ----------
// `expr?` means: if expr is Ok(v) give me v; if it's Err(e), RETURN Err(e) from
// this function right now. It replaces a lot of nested matches / try-catch.
fn get_port(config: &HashMap<&str, &str>) -> Result<u16, ConfigError> {
    let raw = config
        .get("port")
        .ok_or_else(|| ConfigError::MissingKey("port".to_string()))?; // Option -> Result

    let number: i64 = raw.trim().parse().map_err(|e| ConfigError::BadNumber {
        key: "port".to_string(),
        source: e,
    })?; // convert the error type, then propagate

    if !(1..=65535).contains(&number) {
        return Err(ConfigError::OutOfRange {
            key: "port".to_string(),
            value: number,
        });
    }
    Ok(number as u16)
}

// `Box<dyn Error>` is a catch-all error type for applications (libraries should
// prefer their own enum; crates `thiserror` and `anyhow` automate both styles —
// see project-task-manager).
fn parse_and_double(text: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let n: i32 = text.parse()?; // ParseIntError converts into Box<dyn Error> via `From`
    Ok(n * 2)
}

fn main() {
    // Handle results with match...
    let mut config = HashMap::new();
    config.insert("port", "8080");
    match get_port(&config) {
        Ok(p) => println!("port = {p}"),
        Err(e) => println!("error: {e}"),
    }

    // ...and show each error variant.
    let cases: [(&str, Option<&str>); 4] = [
        ("good", Some("443")),
        ("missing", None),
        ("not a number", Some("http")),
        ("too big", Some("70000")),
    ];
    for (label, value) in cases {
        let mut cfg = HashMap::new();
        if let Some(v) = value {
            cfg.insert("port", v);
        }
        match get_port(&cfg) {
            Ok(p) => println!("{label:>12}: ok -> {p}"),
            Err(e) => println!("{label:>12}: error -> {e}"),
        }
    }

    // Result has the same handy helpers as Option:
    let r: Result<i32, String> = Ok(3);
    println!("map = {:?}", r.clone().map(|n| n + 1));
    let failed = "boom".parse::<i32>(); // an Err(ParseIntError)
    println!("unwrap_or = {}", failed.unwrap_or(0));
    println!("is_ok = {}", r.is_ok());

    // Boxed errors with `?`:
    println!("{:?}", parse_and_double("21").ok());
    if let Err(e) = parse_and_double("twenty-one") {
        println!("could not double: {e}");
    }

    // `main` itself can return Result (see project-task-manager for that pattern);
    // here we collect results to show "all or nothing" parsing:
    let inputs = ["1", "2", "x", "4"];
    let all: Result<Vec<i32>, _> = inputs.iter().map(|s| s.parse::<i32>()).collect();
    println!("all-or-nothing parse = {:?}", all.is_err());
    let good: Vec<i32> = inputs.iter().filter_map(|s| s.parse().ok()).collect();
    println!("skip failures        = {good:?}");
}

// TRY THIS
//   1. Replace one `?` with `.unwrap()` and feed it bad data: you get a panic
//      instead of a handled error. That is the difference between the two.
//   2. Add a new ConfigError variant and watch Display's match complain.
//
// EXERCISE
//   Write `fn parse_kv(line: &str) -> Result<(String, i32), String>` for lines
//   like "age=42". (Exercise 11 in the `exercises` crate.)
//
// NEXT: 12_traits_generics — shared behaviour without inheritance.
