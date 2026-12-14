// ============================================================
// Lesson 13 — Lifetimes
//
// RUN: cargo run -p lessons --bin 13_lifetimes
//
// New idea #7. A LIFETIME is the span of code during which a reference is
// valid. You already rely on them: lesson 06's "no dangling references".
// Most of the time the compiler infers them. You only write them (`'a`) when
// a function or struct holds references and the compiler can't tell which
// input a returned reference comes from.
//
// Lifetime annotations do NOT change how long anything lives. They DESCRIBE
// relationships so the compiler can check them: "the result lives no longer
// than the shortest-lived input".
// ============================================================

// Without annotations this wouldn't compile: does the result borrow from `a`
// or from `b`? We say: both inputs and the output share lifetime 'a.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// Here only `text` matters for the output, so only it carries the lifetime.
// `separator` can have any (unrelated) lifetime.
fn first_part<'a>(text: &'a str, separator: &str) -> &'a str {
    text.split(separator).next().unwrap_or(text)
}

// ---------- lifetime elision: the compiler fills in the obvious cases ----------
// Rules (simplified): with exactly ONE input reference, the output gets its lifetime;
// with `&self`/`&mut self`, outputs get self's lifetime.
// So these need no annotations:
fn first_char(s: &str) -> &str {
    &s[..1]
}

// ---------- structs that hold references ----------
// The struct cannot outlive the string it borrows from.
#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn new(text: &'a str) -> Self {
        let part = text.split('.').next().unwrap_or(text);
        Excerpt { part }
    }

    // Elision: the returned &str is tied to &self.
    fn announce(&self) -> &str {
        println!("excerpt says: {}", self.part);
        self.part
    }
}

// ---------- 'static ----------
// `'static` means "valid for the whole program". String literals have it
// because they live in the binary itself.
fn greeting() -> &'static str {
    "hello from the binary"
}

fn main() {
    // Same scope: fine.
    let s1 = String::from("a long string");
    let s2 = String::from("short");
    let result = longest(&s1, &s2);
    println!("longest = {result}");

    // Different scopes: the result may only be used while BOTH inputs are alive.
    let outer = String::from("outer string lives long");
    let picked;
    {
        let inner = String::from("inner");
        picked = longest(&outer, &inner).to_string(); // copy out into an owned String
        // If we kept the reference instead and used it after this block,
        // the compiler would reject it: `inner` doesn't live long enough.
    }
    println!("picked = {picked}");

    println!("first_part = {}", first_part("key=value", "="));
    println!("first_char = {}", first_char("Rust"));

    let novel = String::from("Call me Ishmael. Some years ago...");
    let excerpt = Excerpt::new(&novel);
    excerpt.announce();
    println!("{excerpt:?}");
    // drop(novel);          // <- ERROR if uncommented and `excerpt` is used afterwards:
    // println!("{excerpt:?}"); //    cannot move out of `novel` because it is borrowed.

    println!("{}", greeting());
}

// TRY THIS
//   1. Remove `<'a>` and the `'a` annotations from `longest` and read the error.
//   2. In `main`, replace `.to_string()` with a plain reference and use `picked`
//      after the inner block closes. Read "borrowed value does not live long enough".
//
// EXERCISE
//   Write `fn pick_longer_line<'a>(text: &'a str) -> &'a str` returning the
//   longest line of a multi-line string. (Exercise 13 in `exercises`.)
//
// NEXT: 14_closures_iterators — functional-style code with zero overhead.
