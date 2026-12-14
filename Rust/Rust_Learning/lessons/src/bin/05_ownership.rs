// ============================================================
// Lesson 05 — Ownership
//
// RUN: cargo run -p lessons --bin 05_ownership
//
// New idea #3 — the one that makes Rust Rust. Rust manages memory with NO
// garbage collector and NO manual free()/delete. Instead, the compiler checks
// three rules at compile time:
//
//   1. Every value has exactly ONE owner (a variable).
//   2. When the owner goes out of scope, the value is dropped (memory freed).
//   3. Assigning/passing a value MOVES ownership (for types that own heap data).
//
// Result: no use-after-free, no double-free, no leaks in normal code — and zero
// runtime cost. In C++ this is what RAII + std::unique_ptr give you, but here
// the compiler ENFORCES it everywhere.
// ============================================================

fn main() {
    // ---------- scope and drop ----------
    {
        let s = String::from("hello"); // s owns heap memory
        println!("inside scope: {s}");
    } // <- s goes out of scope here; Rust calls `drop` and frees the memory.

    // ---------- move ----------
    let a = String::from("moved");
    let b = a; // ownership MOVES from a to b. `a` is no longer valid.
    // println!("{a}"); // <- ERROR: borrow of moved value: `a`. Uncomment to see.
    println!("b owns: {b}");
    // Why? If both a and b "owned" the string, both would free it at scope end
    // (a double free). A move makes that impossible by construction.

    // ---------- clone: an explicit deep copy ----------
    let original = String::from("clone me");
    let copy = original.clone(); // allocates a second buffer and copies the bytes
    println!("original = {original}, copy = {copy}");
    // `.clone()` is visible in the source, so expensive copies never hide.

    // ---------- Copy types: cheap, stack-only values are copied, not moved ----------
    let x = 5;
    let y = x; // integers implement the `Copy` trait
    println!("x = {x}, y = {y}"); // both still usable

    // Copy types: all integers, floats, bool, char, and tuples/arrays of Copy types.
    // NOT Copy: String, Vec<T>, Box<T>, anything that owns heap memory.

    // ---------- ownership and functions ----------
    let text = String::from("passed in");
    takes_ownership(text); // text is moved into the function...
    // println!("{text}"); // <- ERROR: value moved. The function dropped it.

    let number = 42;
    makes_copy(number); // i32 is Copy, so `number` is still valid
    println!("number is still {number}");

    // Returning ownership back (clumsy; lesson 06 shows the better way: borrowing):
    let s1 = String::from("give and take");
    let s2 = takes_and_gives_back(s1);
    println!("got it back: {s2}");

    // ---------- dropping explicitly ----------
    let big = vec![1, 2, 3];
    drop(big); // frees now instead of at end of scope
    // `big` can't be used any more — it was moved into `drop`.

    // ---------- watch Drop happen ----------
    let _first = Noisy("first");
    let _second = Noisy("second");
    println!("end of main: values drop in REVERSE order of creation");
}

fn takes_ownership(s: String) {
    println!("function owns: {s}");
} // `s` dropped here

fn makes_copy(n: i32) {
    println!("function got a copy: {n}");
}

fn takes_and_gives_back(s: String) -> String {
    s // moving it back out
}

// A type with a custom destructor, like a C++ destructor.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

// TRY THIS
//   1. Uncomment each `// ERROR` line one at a time and read the compiler's
//      explanation. It even points at the line where the move happened.
//   2. Change `String::from("moved")` to an integer. Why does the error vanish?
//
// EXERCISE
//   Write `fn longest_owned(a: String, b: String) -> String` that returns the
//   longer string. What happens to the other one? (It's dropped. Prove it by
//   wrapping a value in `Noisy`.)
//
// NEXT: 06_borrowing — using a value without taking ownership.
