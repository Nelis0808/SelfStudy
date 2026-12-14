// ============================================================
// Lesson 17 — Concurrency: threads, channels, Arc<Mutex>
//
// RUN: cargo run -p lessons --bin 17_concurrency
//
// "Fearless concurrency": the ownership and borrowing rules also prevent DATA
// RACES at compile time. Code that could race simply doesn't compile.
// (You can still deadlock — that's a logic problem, not a memory problem.)
//
// Two marker traits make this work:
//   Send — a value can be MOVED to another thread
//   Sync — a value can be SHARED (&T) between threads
// Rc<T> is neither, so using it across threads is a compile error. Use Arc<T>.
// ============================================================
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    // ---------- spawn + join ----------
    let handle = thread::spawn(|| {
        let mut sum = 0u64;
        for i in 1..=1_000_000u64 {
            sum += i;
        }
        sum // the thread's return value
    });
    // `join` waits for the thread and gives back its result (Err if it panicked).
    let sum = handle.join().unwrap();
    println!("thread computed {sum}");

    // ---------- move closures ----------
    // The new thread may outlive this function, so it must OWN what it uses.
    let data = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        println!("thread sees {data:?}");
        data.len()
    });
    println!("len from thread = {}", handle.join().unwrap());
    // println!("{data:?}"); // <- ERROR: moved into the thread

    // ---------- scoped threads: borrow instead of move ----------
    let numbers = [1, 2, 3, 4, 5, 6];
    let (left, right) = numbers.split_at(3);
    let (a, b) = thread::scope(|s| {
        let ha = s.spawn(|| left.iter().sum::<i32>());
        let hb = s.spawn(|| right.iter().sum::<i32>());
        (ha.join().unwrap(), hb.join().unwrap())
    }); // all scoped threads are guaranteed finished here, so borrowing is safe
    println!("scoped sums = {a} + {b} = {}", a + b);

    // ---------- channels: share memory by communicating ----------
    // mpsc = multiple producers, single consumer.
    let (tx, rx) = mpsc::channel();
    let mut producers = Vec::new();
    for id in 0..3 {
        let tx = tx.clone(); // one sender per producer
        producers.push(thread::spawn(move || {
            for n in 0..2 {
                tx.send(format!("worker {id} message {n}")).unwrap();
                thread::sleep(Duration::from_millis(5));
            }
        }));
    }
    drop(tx); // drop the ORIGINAL sender, or the receiver would wait forever
    let mut messages: Vec<String> = rx.iter().collect(); // ends when all senders are gone
    messages.sort(); // arrival order varies; sort for stable output
    for m in &messages {
        println!("received: {m}");
    }
    for p in producers {
        p.join().unwrap();
    }

    // ---------- Arc<Mutex<T>>: shared mutable state ----------
    // Arc  = atomic reference counting (shared ownership across threads)
    // Mutex = only one thread at a time can access the inner value
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut guard = counter.lock().unwrap(); // blocks until we hold the lock
                *guard += 1;
            } // guard dropped at the end of each iteration -> lock released automatically
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "mutex counter = {} (expected 8000)",
        *counter.lock().unwrap()
    );

    // ---------- atomics: lock-free counters ----------
    let hits = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let hits = Arc::clone(&hits);
            thread::spawn(move || {
                for _ in 0..1000 {
                    hits.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "atomic counter = {} (expected 4000)",
        hits.load(Ordering::SeqCst)
    );

    // ---------- RwLock: many readers OR one writer ----------
    let config = Arc::new(RwLock::new(String::from("v1")));
    {
        let r1 = config.read().unwrap();
        let r2 = config.read().unwrap(); // two readers at once is fine
        println!("readers see {r1} and {r2}");
    }
    *config.write().unwrap() = String::from("v2");
    println!("after write: {}", config.read().unwrap());
}

// TRY THIS
//   1. Replace `Arc` with `Rc` in the counter example and read the
//      "`Rc<...>` cannot be sent between threads safely" error.
//   2. Remove `drop(tx)` and watch the program hang (Ctrl+C to stop).
//
// EXERCISE
//   Split a Vec<u64> into 4 chunks, sum each in its own scoped thread and add
//   the partial results. (Exercise 17 in the `exercises` crate.)
//
// NEXT: 18_testing_docs — tests, doc comments and doc tests.
