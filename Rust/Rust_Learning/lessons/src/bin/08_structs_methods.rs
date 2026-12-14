// ============================================================
// Lesson 08 — Structs & methods
//
// RUN: cargo run -p lessons --bin 08_structs_methods
//
// Rust has no classes and no inheritance. You get:
//   struct  — data
//   impl    — methods and associated functions for that data
//   trait   — shared behaviour (lesson 12)
// ============================================================

// `#[derive(...)]` asks the compiler to generate common trait implementations.
//   Debug  -> printable with {:?}
//   Clone  -> .clone()
//   PartialEq -> ==
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    email: String,
    age: u32,
    active: bool,
}

// A tuple struct: fields have positions instead of names. Great for "newtypes".
#[derive(Debug)]
struct Meters(f64);

// A unit struct has no fields at all (useful as a marker).
struct Marker;

#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

// All methods live in `impl` blocks.
impl Rectangle {
    // Associated function (no `self`) — like a static method / constructor.
    // Called with `Rectangle::new(..)`. By convention the constructor is `new`.
    fn new(width: f64, height: f64) -> Self {
        Self { width, height } // field-init shorthand: `width` means `width: width`
    }

    fn square(side: f64) -> Self {
        Self::new(side, side)
    }

    // `&self` = borrow immutably (the common case).
    fn area(&self) -> f64 {
        self.width * self.height
    }

    // `&mut self` = borrow mutably, may change the fields.
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }

    // `self` (by value) = consumes the struct; the caller can't use it afterwards.
    fn into_dimensions(self) -> (f64, f64) {
        (self.width, self.height)
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }
}

fn main() {
    // ---------- creating and using a struct ----------
    let mut user = User {
        name: String::from("Ana"),
        email: String::from("ana@example.com"),
        age: 29,
        active: true,
    };
    user.age += 1; // the WHOLE struct must be `mut` to change one field
    println!("{user:?}");
    println!("{user:#?}"); // pretty-printed debug

    // ---------- struct update syntax ----------
    let other = User {
        name: String::from("Ben"),
        ..user.clone() // take the remaining fields from `user`
    };
    println!("{} <{}>", other.name, other.email);
    println!("same user? {}", user == other);

    // ---------- tuple + unit structs ----------
    let distance = Meters(12.5);
    println!("distance = {} m ({distance:?})", distance.0);
    let _marker = Marker;

    // ---------- methods ----------
    let mut rect = Rectangle::new(3.0, 4.0);
    println!("area = {}", rect.area()); // `rect.area()` is sugar for `Rectangle::area(&rect)`
    rect.scale(2.0);
    println!("scaled: {rect:?}, area = {}", rect.area());

    let sq = Rectangle::square(5.0);
    println!("rect can hold square? {}", rect.can_hold(&sq));

    let (w, h) = rect.into_dimensions(); // `rect` is moved here
    println!("w = {w}, h = {h}");
    // println!("{rect:?}"); // <- ERROR: rect was consumed by into_dimensions.
}

// TRY THIS
//   1. Remove `#[derive(Debug)]` from Rectangle and read the error from `{:?}`.
//   2. Make `user` immutable (drop `mut`) and see the error on `user.age += 1`.
//
// EXERCISE
//   Add a `Circle { radius: f64 }` struct with `area()` and `circumference()`
//   methods. (Pi is `std::f64::consts::PI`.)
//
// NEXT: 09_enums_match — types that can be one of several things.
