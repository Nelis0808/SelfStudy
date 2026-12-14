// ============================================================
// Lesson 04 — Functions & expressions
//
// RUN: cargo run -p lessons --bin 04_functions
// ============================================================

// Parameter types are mandatory. The return type follows `->`.
fn add(a: i32, b: i32) -> i32 {
    // The LAST expression in a block, WITHOUT a semicolon, is the return value.
    a + b
}

// Adding a semicolon turns an expression into a statement (value thrown away).
// That's the #1 beginner gotcha. This function would NOT compile with `a * b;`
// because the body would then evaluate to `()` instead of i32.
fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

// `return` exists too — use it for early exits.
fn absolute(n: i32) -> i32 {
    if n < 0 {
        return -n;
    }
    n
}

// Returning several values: use a tuple.
fn min_max(values: &[i32]) -> (i32, i32) {
    let mut min = values[0];
    let mut max = values[0];
    for &v in values {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    (min, max)
}

// No default arguments and no overloading in Rust: use different names,
// Option parameters, or (later) builder structs / traits.
fn greet(name: &str, shout: bool) -> String {
    let text = format!("Hello, {name}!");
    if shout { text.to_uppercase() } else { text }
}

// A function that returns nothing returns `()` (the "unit" type) implicitly.
fn log(message: &str) {
    println!("[log] {message}");
}

// A function that never returns has the special type `!` ("never").
// (Shown only as a curiosity; `panic!` and `loop {}` have this type.)
#[allow(dead_code)] // never called on purpose
fn fail(message: &str) -> ! {
    panic!("{message}");
}

fn main() {
    println!("add(2, 3) = {}", add(2, 3));
    println!("multiply(4, 5) = {}", multiply(4, 5));
    println!("absolute(-9) = {}", absolute(-9));

    let (lo, hi) = min_max(&[4, -2, 9, 0]);
    println!("min = {lo}, max = {hi}");

    println!("{}", greet("Ana", false));
    println!("{}", greet("Ana", true));
    log("functions work");

    // Blocks are expressions too:
    let y = {
        let a = 3;
        let b = 4;
        a * a + b * b // no semicolon -> value of the block
    };
    println!("y = {y}");

    // Functions are values: you can store them and pass them around.
    let op: fn(i32, i32) -> i32 = add;
    println!("op(10, 20) = {}", op(10, 20));
}

// TRY THIS
//   1. Add a semicolon after `a + b` in `add` and read the error message.
//   2. Try calling `add(1)` or `add(1, 2.0)` and read what Rust says.
//
// EXERCISE
//   Write `fn clamp(value: i32, lo: i32, hi: i32) -> i32` using only if/else
//   expressions (no `return` keyword).
//
// NEXT: 05_ownership — the idea that makes Rust Rust.
