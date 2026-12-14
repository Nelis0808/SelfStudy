// ============================================================
// Lesson 14 — Closures & iterators
//
// RUN: cargo run -p lessons --bin 14_closures_iterators
//
// Closures = anonymous functions that can capture variables from around them
// (lambdas in C++/Java/Python). Iterators = lazy sequences you transform with
// chained adaptors (like Java streams or Python generators) — but the compiler
// turns them into the same machine code as a hand-written loop.
// ============================================================

fn apply<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 {
    f(value)
}

// Return a closure: `impl Fn` hides the unnameable closure type.
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n // `move` copies/moves the captured `n` into the closure
}

fn main() {
    // ---------- closures ----------
    let add_one = |x: i32| x + 1; // types usually inferred
    let double = |x| x * 2;
    println!("{} {}", add_one(5), double(5));

    // Closures capture their environment:
    let threshold = 10;
    let is_big = |n: i32| n > threshold; // borrows `threshold`
    println!("15 big? {}, 5 big? {}", is_big(15), is_big(5));

    // Three closure traits, picked automatically from what the body does:
    //   Fn      — only reads captured values (can be called many times)
    //   FnMut   — mutates captured values
    //   FnOnce  — moves captured values out (can be called once)
    let mut count = 0;
    let mut increment = || count += 1;
    increment();
    increment();
    println!("count = {count}");

    println!("apply = {}", apply(|x| x * x, 7));
    let add5 = make_adder(5);
    println!("make_adder(5)(10) = {}", add5(10));

    // ---------- iterators ----------
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Adaptors (`map`, `filter`, ...) are LAZY: nothing runs until a consumer
    // (`collect`, `sum`, `for`, ...) pulls values through.
    let squares_of_evens: Vec<i32> = numbers
        .iter()
        .filter(|&&n| n % 2 == 0) // keep evens
        .map(|&n| n * n) // square them
        .collect(); // consume into a Vec
    println!("squares of evens = {squares_of_evens:?}");

    let total: i32 = numbers.iter().sum();
    let product: i64 = numbers.iter().map(|&n| n as i64).product();
    println!("sum = {total}, product = {product}");

    println!(
        "max = {:?}, min = {:?}",
        numbers.iter().max(),
        numbers.iter().min()
    );
    println!("any > 9? {}", numbers.iter().any(|&n| n > 9));
    println!("all > 0? {}", numbers.iter().all(|&n| n > 0));
    println!("first > 4 = {:?}", numbers.iter().find(|&&n| n > 4));
    println!("position of 7 = {:?}", numbers.iter().position(|&n| n == 7));
    println!(
        "count of odds = {}",
        numbers.iter().filter(|&&n| n % 2 == 1).count()
    );

    // fold: the general reducer (accumulator pattern)
    let sum_of_squares = numbers.iter().fold(0, |acc, &n| acc + n * n);
    println!("sum of squares = {sum_of_squares}");

    // zip, enumerate, take, skip, chain, windows, chunks
    let letters = ["a", "b", "c"];
    let pairs: Vec<(usize, &str)> = letters.iter().copied().enumerate().collect();
    println!("enumerate = {pairs:?}");
    let zipped: Vec<_> = numbers.iter().zip(letters.iter()).collect();
    println!("zip = {zipped:?}");
    println!(
        "take(3).skip(1) = {:?}",
        numbers.iter().take(3).skip(1).collect::<Vec<_>>()
    );
    println!("windows(3) first = {:?}", numbers.windows(3).next());
    println!("chunks(4) = {:?}", numbers.chunks(4).collect::<Vec<_>>());

    // Three flavours of iteration over a Vec:
    //   .iter()       -> yields &T       (borrow)
    //   .iter_mut()   -> yields &mut T   (borrow mutably)
    //   .into_iter()  -> yields T        (consumes the Vec)
    let mut v = vec![1, 2, 3];
    v.iter_mut().for_each(|n| *n *= 10);
    println!("iter_mut = {v:?}");
    let owned: Vec<String> = v.into_iter().map(|n| format!("#{n}")).collect();
    println!("into_iter = {owned:?}");

    // Ranges are iterators too; infinite ones work thanks to laziness:
    let first_squares: Vec<u64> = (1..).map(|n| n * n).take_while(|&sq| sq < 50).collect();
    println!("squares below 50 = {first_squares:?}");

    // Implementing Iterator for your own type is just one method: `next`.
    let fib: Vec<u64> = Fibonacci { a: 0, b: 1 }.take(10).collect();
    println!("fibonacci = {fib:?}");
}

struct Fibonacci {
    a: u64,
    b: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let current = self.a;
        self.a = self.b;
        self.b += current;
        Some(current) // never None: an infinite iterator, so callers use .take(n)
    }
}

// TRY THIS
//   1. Remove `.collect()` from the first chain and print it: you get an
//      iterator object, not values — proof of laziness.
//   2. Remove `move` from `make_adder` and read the error about `n`'s lifetime.
//
// EXERCISE
//   Using only iterator adaptors, write `fn sum_of_odd_squares(v: &[i32]) -> i32`.
//   (Exercise 14 in the `exercises` crate.)
//
// NEXT: 15_modules — organising code across files and namespaces.
