// ============================================================
// Lesson 06 — Borrowing & references
//
// RUN: cargo run -p lessons --bin 06_borrowing
//
// Instead of moving a value into a function, you can BORROW it with a
// reference (`&`). The owner keeps ownership; the borrower just looks.
//
// The borrow-checker rules (checked at compile time):
//   - You may have ANY NUMBER of shared references (&T)   ... OR ...
//   - EXACTLY ONE mutable reference (&mut T)  — never both at the same time.
//   - References must never outlive the value they point to (lesson 13).
//
// This is "readers-writer lock" logic enforced by the compiler: it prevents data
// races and iterator invalidation (the classic C++ `vec.push_back` inside a
// range-for crash) before the program runs.
// ============================================================

fn main() {
    // ---------- shared (immutable) references ----------
    let s = String::from("hello");
    let len = calculate_length(&s); // `&s` creates a reference; s is NOT moved
    println!("'{s}' has length {len}"); // s is still usable

    // Many shared references at once are fine:
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {r1}, r2 = {r2}");

    // ---------- mutable references ----------
    let mut text = String::from("hello");
    append_world(&mut text); // need `mut` on the variable AND `&mut` at the call
    println!("after mutation: {text}");

    // Only ONE mutable reference at a time:
    let m1 = &mut text;
    // let m2 = &mut text; // <- ERROR: cannot borrow `text` as mutable more than once
    m1.push('!');
    println!("{m1}");

    // ---------- shared XOR mutable ----------
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0]; // shared borrow of `numbers`...
    println!("first = {first}");
    // numbers.push(4);  // <- ERROR if `first` were used AFTER this line:
    //                   //    push may reallocate and leave `first` dangling.
    //                   // This is exactly the bug C++ lets you write.
    numbers.push(4); // fine here: `first` is no longer used (non-lexical lifetimes)
    println!("numbers = {numbers:?}");

    // ---------- dereferencing ----------
    let mut value = 10;
    let r = &mut value;
    *r += 5; // `*` follows the reference to the actual value
    println!("value = {value}");

    // ---------- no dangling references ----------
    // fn dangle() -> &String { let s = String::new(); &s }
    // ^ ERROR: would return a reference to something dropped at the end of the function.
    // The compiler asks you to return the String itself (move it out) instead.
    let owned = no_dangle();
    println!("{owned}");

    // ---------- which one to use? ----------
    // Read only?      -> fn f(x: &T)
    // Modify in place? -> fn f(x: &mut T)
    // Consume/store it? -> fn f(x: T)        (takes ownership)
}

// Taking `&String` is deliberate here to show the reference type; idiomatic
// code takes `&str` instead (lesson 07).
#[allow(clippy::ptr_arg)]
fn calculate_length(s: &String) -> usize {
    s.len()
} // `s` is only a reference, so nothing is dropped here

fn append_world(s: &mut String) {
    s.push_str(", world");
}

fn no_dangle() -> String {
    String::from("moved out safely")
}

// TRY THIS
//   1. Uncomment `let m2 = &mut text;` and read the error.
//   2. Move `numbers.push(4)` ABOVE `println!("first = {first}")` and see the error.
//
// EXERCISE
//   Write `fn swap_first_last(v: &mut Vec<i32>)` that swaps the first and last
//   elements in place. (Hint: `v.swap(0, v.len() - 1)`.)
//
// NEXT: 07_slices_strings — borrowing a PART of a collection.
