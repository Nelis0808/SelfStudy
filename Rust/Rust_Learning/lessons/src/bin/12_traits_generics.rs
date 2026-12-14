// ============================================================
// Lesson 12 — Traits & generics
//
// RUN: cargo run -p lessons --bin 12_traits_generics
//
// New idea #6: TRAITS INSTEAD OF INHERITANCE.
// A trait is a set of methods a type promises to provide (like a Java interface
// or a C++20 concept / abstract base class). Types implement traits; there is
// no class hierarchy and no inherited fields.
//
// Generics = write code once for many types. They are resolved at compile time
// (monomorphisation, like C++ templates) so they cost nothing at runtime.
// ============================================================
use std::fmt::Display;

// ---------- defining a trait ----------
trait Speak {
    fn name(&self) -> String;

    // Required method: no body, each implementor must provide it.
    fn sound(&self) -> String;

    // Default method: implementors get this for free, or may override it.
    fn speak(&self) -> String {
        format!("{} says {}", self.name(), self.sound())
    }
}

struct Dog;
struct Cat {
    lives: u8,
}

impl Speak for Dog {
    fn name(&self) -> String {
        "Dog".to_string()
    }
    fn sound(&self) -> String {
        "woof".to_string()
    }
}

impl Speak for Cat {
    fn name(&self) -> String {
        format!("Cat ({} lives left)", self.lives)
    }
    fn sound(&self) -> String {
        "meow".to_string()
    }
    // Override the default.
    fn speak(&self) -> String {
        format!("{} purrs: {}", self.name(), self.sound())
    }
}

// ---------- traits as parameters ----------
// "Anything that implements Speak" — static dispatch, resolved at compile time.
fn announce(animal: &impl Speak) {
    println!("{}", animal.speak());
}

// The same thing written with an explicit generic parameter and a trait BOUND.
fn announce_twice<T: Speak>(animal: &T) {
    println!("{0} / {0}", animal.speak());
}

// Several bounds and a `where` clause keep long signatures readable.
fn show_largest<T>(items: &[T]) -> Option<&T>
where
    T: PartialOrd + Display,
{
    let mut largest = items.first()?;
    for item in items {
        if item > largest {
            largest = item;
        }
    }
    println!("largest of {} items is {largest}", items.len());
    Some(largest)
}

// ---------- generic structs ----------
#[derive(Debug)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T: PartialOrd + Copy> Pair<T> {
    fn max(&self) -> T {
        if self.a > self.b { self.a } else { self.b }
    }
}

// ---------- dynamic dispatch: trait objects ----------
// When you need a collection of DIFFERENT types behind one trait, use `dyn Trait`.
// This is like a virtual function call: one pointer lookup at runtime.
fn chorus(animals: &[Box<dyn Speak>]) {
    for a in animals {
        println!("chorus: {}", a.speak());
    }
}

// ---------- implementing std traits for your own types ----------
struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl Display for Fahrenheit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.1}°F", self.0)
    }
}

fn main() {
    announce(&Dog);
    announce(&Cat { lives: 9 });
    announce_twice(&Dog);

    show_largest(&[3, 9, 2]);
    show_largest(&["pear", "apple", "zebra"]);
    show_largest(&[1.5, 0.2]);
    println!("empty -> {:?}", show_largest::<i32>(&[]));

    let p = Pair { a: 10, b: 4 };
    println!("{p:?} max = {}", p.max());

    let zoo: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat { lives: 7 })];
    chorus(&zoo);

    let boiling: Fahrenheit = Celsius(100.0).into(); // `From` gives you `Into` for free
    println!("100°C = {boiling}");

    // Common derivable traits you've now seen: Debug, Clone, Copy, PartialEq, PartialOrd.
    // Others worth knowing: Default, Hash, Eq, Ord, Iterator, Drop, Display, From.
}

// TRY THIS
//   1. Add a `Fish` that implements Speak and add it to `zoo`.
//   2. Call `show_largest(&[Dog, Dog])` — the compiler explains which bound is missing.
//
// EXERCISE
//   Define a trait `Area { fn area(&self) -> f64; }` and implement it for two
//   shapes, then write `fn total_area(shapes: &[Box<dyn Area>]) -> f64`.
//   (Exercise 12 in the `exercises` crate.)
//
// NEXT: 13_lifetimes — how the compiler proves references stay valid.
