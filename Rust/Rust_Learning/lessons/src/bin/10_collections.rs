// ============================================================
// Lesson 10 — Collections: Vec, HashMap, HashSet
//
// RUN: cargo run -p lessons --bin 10_collections
//
// These live on the heap and can grow. All are in the standard library.
//   Vec<T>        ~ std::vector<T> / ArrayList<T> / Python list
//   HashMap<K,V>  ~ std::unordered_map / HashMap / Python dict
//   HashSet<T>    ~ std::unordered_set / HashSet / Python set
// ============================================================
use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    // ---------- Vec<T> ----------
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    let mut w = vec![10, 20, 30]; // the `vec!` macro is the usual way to create one
    w.extend([40, 50]);
    println!("v = {v:?}, w = {w:?}");

    // Reading: indexing PANICS when out of range, `.get()` returns an Option.
    println!("v[0] = {}", v[0]);
    println!("v.get(10) = {:?}", v.get(10));
    println!("first = {:?}, last = {:?}", v.first(), v.last());

    // Modifying
    v.sort();
    println!("sorted = {v:?}");
    v.reverse();
    let popped = v.pop(); // returns Option<T>
    println!("popped = {popped:?}, v = {v:?}");
    v.insert(1, 99);
    v.remove(0);
    println!("after insert/remove = {v:?}");
    w.retain(|n| n % 20 != 0); // keep only elements where the closure is true
    println!("retain = {w:?}");

    // Iterating: by shared ref, by mutable ref, or by value (consumes the Vec)
    for n in &v {
        print!("{n} ");
    }
    println!();
    for n in &mut v {
        *n *= 2; // modify in place
    }
    println!("doubled = {v:?}");
    let total: i32 = v.iter().sum();
    println!("sum = {total}, contains 198? {}", v.contains(&198));

    // ---------- HashMap<K, V> ----------
    let mut ages: HashMap<String, u32> = HashMap::new();
    ages.insert("Ana".to_string(), 29);
    ages.insert("Ben".to_string(), 35);
    ages.insert("Ana".to_string(), 30); // overwrites the old value

    println!("Ana = {:?}", ages.get("Ana")); // get returns Option<&V>
    println!("Zed = {:?}", ages.get("Zed"));
    println!("has Ben? {}", ages.contains_key("Ben"));

    // The `entry` API: "insert if missing, then modify" in one step.
    // Classic use: counting words.
    let text = "the quick brown fox jumps over the lazy dog the end";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    // HashMap order is random; sort for stable output.
    let mut pairs: Vec<_> = counts.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("top words: {:?}", &pairs[..3]);

    // BTreeMap keeps keys sorted (use it when you need ordered iteration).
    let mut sorted: BTreeMap<&str, i32> = BTreeMap::new();
    sorted.insert("pear", 3);
    sorted.insert("apple", 1);
    sorted.insert("mango", 2);
    println!("BTreeMap in key order: {sorted:?}");

    // ---------- HashSet<T> ----------
    let a: HashSet<i32> = [1, 2, 3, 4].into_iter().collect();
    let b: HashSet<i32> = [3, 4, 5].into_iter().collect();
    let mut inter: Vec<_> = a.intersection(&b).copied().collect();
    inter.sort();
    let mut union: Vec<_> = a.union(&b).copied().collect();
    union.sort();
    println!("intersection = {inter:?}, union = {union:?}");

    // Deduplicate a list:
    let dupes = [1, 2, 2, 3, 3, 3];
    let unique: HashSet<_> = dupes.iter().collect();
    println!("{} unique values", unique.len());

    // ---------- ownership still applies ----------
    // Inserting an owned String MOVES it into the map.
    let key = String::from("moved-in");
    let mut m = HashMap::new();
    m.insert(key, 1);
    // println!("{key}"); // <- ERROR: key was moved into the map
    println!("{m:?}");
}

// TRY THIS
//   1. Run it several times: the HashMap debug print order changes (randomised
//      hashing protects against hash-flooding attacks). BTreeMap's never does.
//   2. Replace `v[0]` with `v[100]` and read the panic message.
//
// EXERCISE
//   Write `fn word_frequencies(text: &str) -> HashMap<String, usize>` that
//   lower-cases words first. (Exercise 10 in the `exercises` crate.)
//
// NEXT: 11_error_handling — no exceptions: errors are values.
