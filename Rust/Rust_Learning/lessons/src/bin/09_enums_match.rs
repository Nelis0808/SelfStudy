// ============================================================
// Lesson 09 — Enums, Option, match
//
// RUN: cargo run -p lessons --bin 09_enums_match
//
// New idea #4: NO NULL. Rust has no null pointer / None-everywhere problem.
// "Maybe there is a value" is expressed in the type system with Option<T>,
// and the compiler forces you to handle the "nothing" case.
//
// Rust enums are also much more powerful than C++/Java enums: each variant
// can carry its own data (these are "algebraic data types" / tagged unions).
// ============================================================

// A simple enum (like a C++ enum class).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

// Variants that carry data — each one can have a different shape.
#[derive(Debug)]
enum Shape {
    Circle(f64),                           // radius
    Rectangle { width: f64, height: f64 }, // named fields
    Point,                                 // no data
}

// Enums can have methods, too.
impl Shape {
    fn area(&self) -> f64 {
        // `match` must cover EVERY variant, or the code doesn't compile.
        // Add a new variant later and the compiler shows you every match to update.
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle { width, height } => width * height,
            Shape::Point => 0.0,
        }
    }
}

impl Direction {
    fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

// ---------- Option<T>: the replacement for null ----------
// The standard library defines it as:
//   enum Option<T> { Some(T), None }
// Written as an explicit loop so you can see what Option does. The idiomatic
// one-liner is `numbers.iter().copied().find(|n| n % 2 == 0)` (lesson 14).
#[allow(clippy::manual_find)]
fn find_first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn describe(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        x if x % 2 == 0 => "positive even", // a match GUARD: extra `if` condition
        _ => "positive odd",
    }
}

fn main() {
    // ---------- plain enum ----------
    let mut heading = Direction::North;
    for _ in 0..5 {
        print!("{heading:?} -> ");
        heading = heading.turn_right();
    }
    println!("{heading:?}");

    // ---------- data-carrying enum ----------
    let shapes = [
        Shape::Circle(1.0),
        Shape::Rectangle {
            width: 2.0,
            height: 3.0,
        },
        Shape::Point,
    ];
    for shape in &shapes {
        println!("{shape:?} has area {:.2}", shape.area());
    }

    // ---------- Option ----------
    let numbers = [1, 3, 8, 5];
    let found = find_first_even(&numbers);
    // You can't use an Option<i32> as an i32. You must unwrap it safely:
    match found {
        Some(n) => println!("first even: {n}"),
        None => println!("no even numbers"),
    }

    // `if let` — a shorter match when you only care about ONE pattern:
    if let Some(n) = find_first_even(&[2, 4]) {
        println!("if let found {n}");
    }

    // `let ... else` — handle the failure case and bail out early:
    let Some(even) = find_first_even(&numbers) else {
        println!("nothing to do");
        return;
    };
    println!("let-else got {even}");

    // Handy Option methods (so you rarely write match by hand):
    let none: Option<i32> = find_first_even(&[1, 3]);
    println!("unwrap_or      = {}", none.unwrap_or(-1));
    println!("map            = {:?}", found.map(|n| n * 10));
    println!("is_some/is_none = {} / {}", found.is_some(), none.is_none());
    println!(
        "and_then chain = {:?}",
        found.and_then(|n| n.checked_sub(1))
    );
    // `.unwrap()` panics on None — fine in quick experiments and tests,
    // avoid it in real code (use `?`, `unwrap_or`, `match`, ...).

    // ---------- match guards and ranges ----------
    for n in [-5, 0, 4, 7] {
        println!("{n} is {}", describe(n));
    }

    // ---------- matching tuples ----------
    let pair = (3, -3);
    match pair {
        (x, y) if x + y == 0 => println!("{pair:?} sums to zero"),
        (x, _) if x % 2 == 1 => println!("first is odd"),
        _ => println!("no match"),
    }
}

// TRY THIS
//   1. Add `Triangle { base: f64, height: f64 }` to Shape and watch the compiler
//      point at the now non-exhaustive `match` in `area`.
//   2. Replace `find_first_even(&[2, 4])` with `&[1, 3]` and see the `if let` skip.
//
// EXERCISE
//   Write `fn safe_divide(a: i32, b: i32) -> Option<i32>` returning None for b == 0.
//
// NEXT: 10_collections — Vec, HashMap and HashSet.
