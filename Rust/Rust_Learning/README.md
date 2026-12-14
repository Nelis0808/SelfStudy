# Learning Rust

A starter kit for learning Rust, built the same way you'd approach a new
language: a short "why this language" primer, **runnable** lessons you can poke
at immediately, a cheat-sheet to reference while you work, practice exercises
with tests, and one small example project that ties the concepts together.

No prior Rust needed. If you know C++, Java, Python or JavaScript you already
have most of the background — the kit points out where Rust is genuinely
different.

---

## 1. Why learn Rust / where it's actually used

Rust is a **compiled, systems-level language** with C++-class speed and control
over memory, but with a compiler that *proves* your code is free of whole bug
classes: use-after-free, double-free, dangling pointers, iterator invalidation
and data races. There is **no garbage collector** and no runtime to speak of.

| Domain | Examples |
|---|---|
| **Command-line tools** | ripgrep, fd, bat, eza, starship, uv and ruff (Python tooling) |
| **Web & cloud infrastructure** | Cloudflare's proxy stack, AWS Firecracker (Lambda/Fargate microVMs), Discord, Dropbox storage |
| **Browsers & runtimes** | Parts of Firefox (Servo/Stylo), Deno, many JS/Python tools |
| **Operating systems** | Rust in the Linux kernel, Windows kernel components, Android |
| **Databases & data** | SurrealDB, TiKV, Polars, DataFusion, Qdrant |
| **WebAssembly** | The best-supported language for compiling to WASM |
| **Embedded & robotics** | Microcontrollers (`embedded-hal`), automotive, drones |
| **AI infrastructure** | Hugging Face `tokenizers`, `safetensors`, Candle, Burn |

The pattern: **where you'd have reached for C/C++ for speed or control, but want
safety and a modern toolchain** (cargo, rustfmt, clippy, built-in tests), Rust
shows up. The trade-off is a steeper first week: the compiler is strict, and you
have to learn *ownership*. This kit spends the most time exactly there.

---

## 2. How this kit is organised

```
Rust/
├── README.md                 This file — the guide
├── Cargo.toml                Workspace: builds all four crates together
├── Cargo.lock                Exact dependency versions (committed on purpose)
├── .gitignore                Ignores target/ (build output)
│
├── lessons/                  One runnable file per concept
│   └── src/
│       ├── lib.rs            Tiny library used by lesson 18 (doc tests)
│       └── bin/
│           ├── 01_hello_cargo.rs         05_ownership.rs       ...
│           ├── 02_variables_types.rs     06_borrowing.rs
│           ├── 03_control_flow.rs        07_slices_strings.rs
│           ├── 04_functions.rs           08_structs_methods.rs
│           ├── 09_enums_match.rs         14_closures_iterators.rs
│           ├── 10_collections.rs         15_modules.rs
│           ├── 11_error_handling.rs      16_smart_pointers.rs
│           ├── 12_traits_generics.rs     17_concurrency.rs
│           └── 13_lifetimes.rs           18_testing_docs.rs
│
├── exercises/                15 rustlings-style exercises (todo!() + tests)
│   └── src/lib.rs
├── solutions/                The same exercises, solved (all tests pass)
│   └── src/lib.rs
│
└── project-task-manager/     A small CLI app: clap + serde + error handling
    ├── README.md             What it does, what it teaches
    ├── src/ (main.rs, lib.rs, task.rs, store.rs, error.rs)
    └── tests/cli.rs          Integration tests against the real binary
```

**Suggested order:**

1. Read §3–5 below (install Rust, anatomy of a program, cargo basics).
2. Work through `lessons/` in numeric order. Each file is short, runnable on its
   own and heavily commented. Run it, then do its **TRY THIS** and **EXERCISE**
   sections: change values, uncomment the `// ERROR` lines, break things, re-run.
   Lessons 05–06 (ownership/borrowing) and 13 (lifetimes) deserve a second pass.
3. After every few lessons do the matching tests in `exercises/`. Each exercise
   names the lesson it practises.
4. Build and read `project-task-manager/` — it uses everything from step 2 in
   one real program.
5. Check §8 for where to go next.

---

## 3. Installing Rust

Rust is installed with **rustup**, which manages compiler versions and updates.
Pick your OS — each block is ready to paste.

**Linux / macOS** (and WSL on Windows)

```bash
# C compiler/linker needed by Rust. Debian/Ubuntu:
sudo apt update && sudo apt install -y build-essential curl
# macOS instead: xcode-select --install

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

**Windows (PowerShell)**

```powershell
winget install --id Rustlang.Rustup -e
# Rust on Windows also needs the Microsoft C++ Build Tools. If you don't have
# Visual Studio yet, install them (choose "Desktop development with C++"):
winget install --id Microsoft.VisualStudio.2022.BuildTools -e
# Then CLOSE and REOPEN PowerShell so the new PATH is picked up.
```

Verify it worked (same on every OS):

```bash
rustc --version
cargo --version
```

This kit was built and tested with **Rust 1.97** and **edition 2024**. Update any
time with:

```bash
rustup update
```

**Editor (optional but strongly recommended):** VS Code + the
[rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
extension gives you inline types, error messages as you type, and "Run | Debug"
buttons above every `fn main` and every `#[test]`.

```bash
code --install-extension rust-lang.rust-analyzer
```

No local install? Use the [Rust Playground](https://play.rust-lang.org/) in the
browser while you get set up (lessons 01–17 run there; only the multi-file
project needs a real install).

---

## 4. Anatomy of a Rust program

```rust
fn main() {                          // (1) every binary starts here
    let name = "Rust";               // (2) a variable (immutable by default!)
    println!("Hello, {name}!");      // (3) a macro call — note the `!`
}                                    // (4) no `return 0;` needed
```

1. **`fn main()`** — the entry point, like `int main()` in C++.
2. **`let`** — declares a variable; the type is inferred. Add `mut` to allow
   changes. (`const` is for compile-time constants.)
3. **`println!`** — ends in `!` because it's a *macro*: it checks the format
   string against its arguments at compile time.
4. The **last expression without a semicolon** is a block's value — Rust is
   expression-oriented (see lesson 04).

### Cargo basics

Cargo is Rust's build tool, package manager, test runner and doc generator in
one. All commands run from this `Rust/` folder (the workspace root); `-p NAME`
picks one crate and `--bin NAME` one program inside it.

| Task | Command |
|---|---|
| Run a lesson | `cargo run -p lessons --bin 05_ownership` |
| Build everything | `cargo build --workspace` |
| Faster feedback: type-check only, no binary | `cargo check --workspace` |
| Optimised build (much faster programs) | `cargo build --release` |
| Run all tests of one crate | `cargo test -p solutions` |
| Run one test by name | `cargo test -p exercises ex05` |
| Lint (catches common mistakes + non-idiomatic code) | `cargo clippy --workspace` |
| Auto-format code | `cargo fmt` |
| Build and open documentation | `cargo doc -p lessons --no-deps --open` |
| Start a new project of your own | `cargo new my_app` |
| Add a dependency | `cargo add serde_json` |
| Update dependencies | `cargo update` |
| Delete build output (can be GBs) | `cargo clean` |

Compare with the other kits in this repo: `cargo run` is `python file.py`
**and** `g++ file.cpp && ./a.out` in one command; `Cargo.toml` is like
`package.json` / `requirements.txt` / `pom.xml`; `Cargo.lock` is like
`package-lock.json`.

---

## 5. Rust vs C++ / Java / Python

| Idea | C++ | Java | Python | **Rust** |
|---|---|---|---|---|
| Memory management | manual / RAII / smart pointers | garbage collector | garbage collector | **ownership** — compile-time, no GC |
| Variables | mutable (use `const`) | mutable (use `final`) | mutable | **immutable by default** (`let mut`) |
| Null | `nullptr` | `null` | `None` | **no null**: `Option<T>` |
| Errors | exceptions | exceptions | exceptions | **no exceptions**: `Result<T, E>` + `?` |
| Dangling pointers | possible (UB) | impossible (GC) | impossible (GC) | **impossible** — borrow checker |
| Data races | possible (UB) | possible | GIL hides them | **impossible** in safe code (`Send`/`Sync`) |
| Classes / inheritance | classes, inheritance | classes, inheritance | classes, inheritance | **`struct` + `impl` + `trait`**, no inheritance |
| Interfaces | abstract classes / concepts | `interface` | duck typing / ABC | **`trait`** |
| Generics | templates | generics (erased) | n/a (dynamic) | **generics + trait bounds**, zero-cost |
| Overloading | yes | yes | no | **no** (use traits / different names) |
| Default arguments | yes | no | yes | **no** (use `Option`, builder pattern) |
| Implicit numeric casts | yes | yes (widening) | n/a | **never** — explicit `as` |
| `switch` | on ints, fall-through | `switch` / patterns | `match` (3.10+) | **`match`** — exhaustive, with patterns |
| Strings | `std::string` / `string_view` | `String` | `str` | **`String` (owned) / `&str` (borrowed)**, UTF-8 |
| Lambdas | `[&](int x){}` | `x -> ...` | `lambda x: ...` | `|x| ...` closures |
| Package manager | CMake/vcpkg/Conan | Maven/Gradle | pip | **cargo** (built in) |
| Tests | gtest etc. | JUnit | pytest | **built in** (`#[test]`) |

### The genuinely new ideas (take these slowly)

1. **Ownership** (lesson 05) — every value has exactly one owner; assigning moves
   it; when the owner goes out of scope the value is freed.
2. **Borrowing** (lesson 06) — `&T` (many readers) *or* `&mut T` (one writer),
   never both. The compiler enforces it.
3. **Lifetimes** (lesson 13) — the compiler proves references never outlive the
   data they point to. Usually invisible; sometimes you annotate (`'a`).
4. **No null** (lesson 09) — absence is `Option<T>`, and you must handle it.
5. **No exceptions** (lesson 11) — failure is a value (`Result<T, E>`); `?`
   propagates it.
6. **Traits instead of inheritance** (lesson 12) — share behaviour by
   implementing traits; compose data with fields.
7. **Expressions everywhere** (lessons 03–04) — `if`, `match` and blocks produce
   values; the final semicolon-less line is the return value.

Everything else (loops, functions, structs, collections) will feel very familiar.
**Expect to fight the compiler for the first few days** — that's the compiler
teaching you. Read its messages carefully; they usually contain the fix.

---

## 6. Core concepts cheat-sheet

Everything below has a matching runnable file in `lessons/src/bin/`.

### Variables & types (02)
```rust
let x = 5;                  // immutable, type inferred (i32)
let mut count: u64 = 0;     // mutable, explicit type
let x = x * 2;              // shadowing: a NEW variable named x
const MAX: u32 = 100;       // compile-time constant
let t: (i32, &str) = (1, "a");     let [a, b, c] = [1, 2, 3];
```

### Control flow (03) and functions (04)
```rust
let label = if n > 0 { "positive" } else { "not positive" };   // `if` is an expression
for i in 0..5 { }  for x in &items { }  while cond { }  loop { break; }
match n { 0 => "zero", 1..=9 => "small", _ => "big" }          // exhaustive

fn add(a: i32, b: i32) -> i32 {
    a + b                    // no semicolon = return value
}
```

### Ownership & borrowing (05, 06) — the new thing
```rust
let a = String::from("hi");
let b = a;                   // MOVE: `a` is no longer usable
let c = b.clone();           // explicit deep copy
fn read(s: &String) {}       // borrow, read-only (many allowed)
fn edit(s: &mut String) {}   // borrow, mutable (only one at a time)
read(&c);  let mut m = c;  edit(&mut m);
```

### Strings & slices (07)
```rust
let owned: String = String::from("hello");     // heap, growable, owned
let view: &str = &owned[1..3];                 // borrowed slice -> "el"
fn takes_text(s: &str) {}                      // accepts &String and literals
```

### Structs, enums, match (08, 09)
```rust
struct Point { x: f64, y: f64 }
impl Point { fn dist(&self) -> f64 { (self.x.powi(2) + self.y.powi(2)).sqrt() } }

enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }
let area = match shape { Shape::Circle(r) => std::f64::consts::PI * r * r, Shape::Rect { w, h } => w * h, Shape::Empty => 0.0 };

let maybe: Option<i32> = Some(3);
if let Some(n) = maybe { println!("{n}"); }
```

### Collections (10)
```rust
let mut v = vec![1, 2, 3];       v.push(4);        let first = v.get(0);   // Option<&i32>
let mut m = HashMap::new();      *m.entry("k").or_insert(0) += 1;
```

### Errors (11)
```rust
fn parse(s: &str) -> Result<i32, std::num::ParseIntError> {
    let n: i32 = s.trim().parse()?;       // `?` returns early on Err
    Ok(n * 2)
}
```

### Traits & generics (12), closures & iterators (14)
```rust
trait Speak { fn speak(&self) -> String; }
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T { /* ... */ }

let evens: Vec<i32> = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).collect();
```

### Smart pointers & concurrency (16, 17)
```rust
let b = Box::new(5);                              // owned heap value
let shared = Rc::new(RefCell::new(0));            // shared + mutable, ONE thread
let total = Arc::new(Mutex::new(0));              // shared + mutable, MANY threads
thread::spawn(move || { *total.lock().unwrap() += 1; });
```

---

## 7. Practice and project

**Exercises.** `exercises/` contains 15 functions that contain `todo!()`.

```bash
cargo test -p exercises          # starts RED: every test fails with "not yet implemented"
cargo test -p exercises ex05     # work on one at a time
cargo test -p solutions          # the finished versions: all green
```

That all 15 tests fail at the start is expected — each one panics on `todo!()`
until you write the code. Compare with `solutions/src/lib.rs` afterwards (the
function signatures and tests are identical).

**Project.** `project-task-manager/` is a complete small CLI app. See its README.

---

## 8. Where to go next

- [The Rust Programming Language ("the Book")](https://doc.rust-lang.org/book/) —
  the official, thorough introduction; this kit follows its order.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — short runnable
  snippets per topic, good for quick lookups.
- [Rustlings](https://github.com/rust-lang/rustlings) — the original small
  exercises (`cargo install rustlings`), good extra practice after `exercises/`.
- [Comprehensive Rust](https://google.github.io/comprehensive-rust/) — Google's
  free course, aimed at developers coming from C++/Java/Python.
- [Standard library docs](https://doc.rust-lang.org/std/) — dense but excellent;
  also available offline with `rustup doc --std`.
- [docs.rs](https://docs.rs/) and [crates.io](https://crates.io/) — documentation
  and packages for every library.
- [Rust Playground](https://play.rust-lang.org/) — run code in the browser.

**Suggested next steps after this kit:**

1. **Async Rust** with `tokio` (not covered here to keep the kit dependency-free):
   the async chapter of the Book, then `tokio.rs/tokio/tutorial`.
2. Extend `project-task-manager` (see its "Try extending it" list), e.g. an HTTP
   API with `axum`.
3. Rewrite a small tool you already have in Python/C++ in Rust — the fastest way
   to find the gaps in your understanding.
4. Rust for **AI** is covered in the sibling `Rust_AI/` kit, if you have it:
   tensors, training, inference and agents in Rust.
