// ============================================================
// Lesson 01 — Hello, Cargo
//
// RUN (from the Rust/ folder):
//   cargo run -p lessons --bin 01_hello_cargo
//
// What you'll learn:
//   - The shape of a Rust program (fn main)
//   - println! and why it has an exclamation mark (it's a MACRO)
//   - How cargo compiles + runs your code
//
// Compare:  C++  `int main() { std::cout << ... }`
//           Python  `print(...)`
// ============================================================

// `fn` declares a function. `main` is the entry point, exactly like in C/C++/Java.
// It returns nothing here (technically the "unit" type `()`), so there is no
// `return 0;` — success is the default.
fn main() {
    // `println!` ends in `!` because it is a *macro*, not a function.
    // Macros run at compile time and can do things functions cannot,
    // like accepting a variable number of arguments and checking the
    // format string against them BEFORE your program ever runs.
    println!("Hello, Rust!");

    // `{}` is a placeholder. The arguments after the string fill the holes.
    let language: &str = "Rust";
    let year: i32 = 2015; // Rust 1.0 shipped in May 2015
    println!("{} 1.0 was released in {}.", language, year);

    // Since Rust 2021 you can also put the variable name right in the braces:
    println!("{language} has been stable since {year}.");

    // `{:?}` is the "debug" format: it prints almost any value for debugging.
    let numbers: [i32; 3] = [1, 2, 3];
    println!("An array printed with {{:?}}: {:?}", numbers);

    // Lines starting with `//` are comments. Documentation comments
    // start with `///` (see lesson 18).

    // What happens when you compile?
    //   cargo build   -> compiles into target/debug/ (fast to compile, slow to run)
    //   cargo run     -> build + run in one go
    //   cargo build --release -> optimised build in target/release/ (slow to compile, FAST to run)
}

// TRY THIS
//   1. Change the text and re-run. Notice cargo only recompiles what changed.
//   2. Delete the `!` after one println and read the compiler error. Rust's
//      error messages are famously helpful: read them top to bottom.
//   3. Run `cargo run -p lessons --bin 01_hello_cargo --release` and look at
//      where the binary landed (target/release/).
//
// EXERCISE
//   Print a three-line "business card" with your name, role and favourite
//   language, using at least one `{}` placeholder and one inline `{name}`.
//
// NEXT: 02_variables_types — variables are immutable by default!
