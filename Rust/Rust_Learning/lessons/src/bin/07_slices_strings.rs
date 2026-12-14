// ============================================================
// Lesson 07 — Slices & strings
//
// RUN: cargo run -p lessons --bin 07_slices_strings
//
// A SLICE is a borrowed view into a contiguous piece of memory:
//   &[T]  — a slice of an array/Vec
//   &str  — a slice of text (UTF-8)
//
// String vs &str is the most common stumbling block, so memorise this:
//   String  = OWNED, growable text on the heap   (like std::string / StringBuilder)
//   &str    = BORROWED view of text, any location (like std::string_view)
// Rule of thumb: take `&str` in function parameters, return `String` when you
// create new text.
// ============================================================

fn main() {
    // ---------- slices of arrays and vectors ----------
    let numbers = [10, 20, 30, 40, 50];
    let middle: &[i32] = &numbers[1..4]; // elements at index 1, 2, 3
    println!("middle = {middle:?}, len = {}", middle.len());
    println!(
        "first two = {:?}, last two = {:?}",
        &numbers[..2],
        &numbers[3..]
    );
    println!("sum of middle = {}", sum(middle));
    println!("sum of whole  = {}", sum(&numbers)); // arrays and Vecs coerce to slices
    let v = vec![1, 2, 3];
    println!("sum of vec    = {}", sum(&v));

    // ---------- string literals are &str ----------
    let literal: &str = "I live in the program binary, forever";
    println!("{literal}");

    // ---------- String: owned and growable ----------
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s += "world"; // `+=` takes a &str
    println!("{s} (len {} bytes, capacity {})", s.len(), s.capacity());

    // Three equivalent ways to make a String from a literal:
    let a = String::from("abc");
    let b = "abc".to_string();
    let c: String = "abc".into();
    println!("{}", a == b && b == c);

    // ---------- &String automatically becomes &str (deref coercion) ----------
    println!("first word of '{s}' is '{}'", first_word(&s));
    println!(
        "first word of literal is '{}'",
        first_word("slices are great")
    );

    // ---------- UTF-8: strings are NOT indexable by position ----------
    let word = "héllo"; // the 'é' takes 2 bytes
    println!(
        "'{word}': {} bytes, {} chars",
        word.len(),
        word.chars().count()
    );
    // let first = word[0]; // <- ERROR: strings can't be indexed with an integer.
    // Byte ranges work but must fall on a character boundary or they panic:
    println!("first byte-slice: {}", &word[0..1]); // "h"
    // Iterate characters instead:
    for (i, ch) in word.char_indices() {
        print!("{i}:{ch} ");
    }
    println!();

    // ---------- useful &str methods ----------
    let line = "  name = Ana  ";
    let trimmed = line.trim();
    println!("trimmed = '{trimmed}'");
    println!("contains 'Ana'? {}", trimmed.contains("Ana"));
    println!("upper = {}", trimmed.to_uppercase()); // returns a new String
    let parts: Vec<&str> = trimmed.split('=').map(|p| p.trim()).collect();
    println!("parts = {parts:?}");
    println!("parse number: {:?}", "42".parse::<i32>());
    println!("parse failure: {:?}", "abc".parse::<i32>().is_err());

    // format! builds a String without printing it:
    let message = format!("{}-{}", "id", 7);
    println!("{message}");
}

fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

// Returns a slice of the INPUT — the compiler guarantees the slice can't
// outlive the string it points into (more in lesson 13).
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

// TRY THIS
//   1. Change `first_word` to take `&String` and call it with a literal. What breaks?
//      (This is why idiomatic code takes &str.)
//   2. Slice "héllo" at 0..2 and read the "not a char boundary" panic.
//
// EXERCISE
//   Write `fn count_vowels(text: &str) -> usize`.
//   (Exercise 07 in the `exercises` crate.)
//
// NEXT: 08_structs_methods — your own data types.
