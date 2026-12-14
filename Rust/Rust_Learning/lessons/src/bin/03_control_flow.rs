// ============================================================
// Lesson 03 — Control flow
//
// RUN: cargo run -p lessons --bin 03_control_flow
//
// New idea #2: almost everything is an EXPRESSION that produces a value —
// including `if`, `match` and blocks `{ ... }`.
// ============================================================

fn main() {
    // ---------- if / else ----------
    let temperature: i32 = 21;
    // No parentheses around the condition, but braces are mandatory.
    // The condition MUST be a bool: `if temperature {}` is a compile error (no truthy ints).
    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("pleasant");
    } else {
        println!("cold");
    }

    // `if` is an expression, so it replaces the ternary operator (`a ? b : c`):
    let label = if temperature >= 20 { "warm" } else { "cool" };
    println!("label = {label}");
    // Both branches must have the same type. No semicolon after "warm" — see lesson 04.

    // ---------- loop ----------
    // `loop` repeats forever until `break`. `break` can hand back a value!
    let mut tries = 0;
    let found_at = loop {
        tries += 1;
        if tries * tries > 50 {
            break tries; // the loop expression evaluates to this
        }
    };
    println!("first n with n*n > 50 is {found_at}");

    // ---------- while ----------
    let mut countdown = 3;
    while countdown > 0 {
        println!("countdown: {countdown}");
        countdown -= 1;
    }

    // ---------- for ----------
    // `for` iterates over anything iterable. Ranges: `a..b` excludes b, `a..=b` includes b.
    for i in 1..=3 {
        println!("for i = {i}");
    }
    let fruits = ["apple", "banana", "cherry"];
    for fruit in fruits {
        println!("fruit: {fruit}");
    }
    // Need the index too? Use `.enumerate()`.
    for (index, fruit) in fruits.iter().enumerate() {
        println!("{index}: {fruit}");
    }
    // Reverse with `.rev()`:
    for n in (1..=3).rev() {
        print!("{n} ");
    }
    println!("liftoff!");

    // ---------- labels: break out of nested loops ----------
    'outer: for a in 1..10 {
        for b in 1..10 {
            if a * b == 42 {
                println!("{a} * {b} = 42");
                break 'outer; // leaves BOTH loops
            }
        }
    }

    // ---------- match (preview; full lesson is 09) ----------
    let n = 7;
    let kind = match n {
        0 => "zero",
        1..=9 => "single digit",
        _ => "bigger", // `_` = catch-all. match MUST be exhaustive.
    };
    println!("{n} is {kind}");
}

// TRY THIS
//   1. Remove the `_ =>` arm in the match and read the "non-exhaustive patterns" error.
//   2. Change `1..=3` to `1..3` and see the difference.
//
// EXERCISE
//   Write FizzBuzz for 1..=20 using for + match on (i % 3, i % 5).
//   (Exercise 03 in the `exercises` crate does this as a function.)
//
// NEXT: 04_functions — signatures, return values and the semicolon rule.
