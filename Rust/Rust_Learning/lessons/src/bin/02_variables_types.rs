// ============================================================
// Lesson 02 — Variables & types
//
// RUN: cargo run -p lessons --bin 02_variables_types
//
// New idea #1: variables are IMMUTABLE by default. You opt in to change
// with `mut`. (C++ is the opposite: everything is mutable unless `const`.)
// ============================================================

fn main() {
    // ---------- let, immutability and mut ----------
    let x = 5; // immutable
    // x = 6;  // <- ERROR: cannot assign twice to immutable variable. Uncomment to see.
    println!("x = {x}");

    let mut counter: i32 = 0; // `mut` = allowed to change
    counter += 1;
    counter += 1;
    println!("counter = {counter}");

    // ---------- shadowing ----------
    // You can re-declare a name with `let`. That is NOT mutation: it creates a
    // brand-new variable that hides the old one. It can even change the type!
    let spaces = "   ";
    let spaces = spaces.len(); // was &str, is now usize
    println!("spaces = {spaces}");

    // ---------- scalar types ----------
    // Integers: i8 i16 i32 i64 i128 isize (signed), u8 u16 u32 u64 u128 usize (unsigned)
    // Default integer type is i32. `usize` is the pointer-sized unsigned int used for indexing.
    let small: u8 = 255;
    let big: i64 = 9_000_000_000; // underscores are just for readability
    println!("u8 max = {small}, big = {big}");
    println!("i32 range: {} ..= {}", i32::MIN, i32::MAX);

    // Overflow is NOT silent undefined behaviour like in C++:
    //   - in debug builds it panics,
    //   - you choose explicit behaviour with checked_/wrapping_/saturating_ methods.
    println!("255u8 + 1 checked   = {:?}", small.checked_add(1));
    println!("255u8 + 1 wrapping  = {}", small.wrapping_add(1));
    println!("255u8 + 1 saturated = {}", small.saturating_add(1));

    // Floats: f32 and f64 (default f64)
    let gravity = 9.81_f64; // m/s²
    println!("g = {gravity:.1}"); // `.1` = one decimal

    // bool and char. A `char` is a Unicode scalar value (4 bytes), not a byte!
    let is_rust_fun = true;
    let crab = '🦀';
    println!("fun? {is_rust_fun}, mascot: {crab}");

    // ---------- NO implicit numeric conversion ----------
    let a: i32 = 10;
    let b: i64 = a as i64 * 3; // explicit cast with `as`
    println!("b = {b}");
    // let c: i64 = a;  // <- ERROR: expected i64, found i32. Rust never converts silently.

    // ---------- compound types: tuples and arrays ----------
    let person: (&str, u32, bool) = ("Ana", 29, true);
    let (name, age, _active) = person; // destructuring
    println!("{name} is {age}; first field via index: {}", person.0);

    let days = ["Mon", "Tue", "Wed"]; // fixed length, all same type, lives on the stack
    println!("{} days, first = {}, all = {:?}", days.len(), days[0], days);
    let zeros = [0; 5]; // five zeros
    println!("zeros = {zeros:?}");
    // Indexing out of bounds PANICS at runtime (safe: no silent memory corruption).

    // ---------- constants ----------
    // `const` needs a type annotation, is always immutable, and is inlined at compile time.
    const SECONDS_PER_DAY: u32 = 24 * 60 * 60;
    println!("seconds per day = {SECONDS_PER_DAY}");
}

// TRY THIS
//   1. Uncomment `x = 6;` and read the error. Note how it suggests `let mut x`.
//   2. Change `small` to 256 — the compiler rejects an out-of-range literal.
//   3. Print `std::mem::size_of::<char>()` and compare with `size_of::<u8>()`.
//
// EXERCISE
//   Declare a tuple holding (city, population, is_capital), destructure it,
//   then shadow `population` with a value converted to f64 in millions.
//
// NEXT: 03_control_flow — if/else, loops and `loop` with a return value.
