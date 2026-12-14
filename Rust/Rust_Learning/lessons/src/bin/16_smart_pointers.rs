// ============================================================
// Lesson 16 — Smart pointers: Box, Rc, RefCell
//
// RUN: cargo run -p lessons --bin 16_smart_pointers
//
// A smart pointer owns data AND adds behaviour. Rust's std ones:
//
//   Box<T>       single owner, data on the HEAP            ~ std::unique_ptr<T>
//   Rc<T>        many owners via reference counting         ~ std::shared_ptr<T> (single thread)
//   Arc<T>       like Rc but thread-safe (lesson 17)        ~ std::shared_ptr<T> (atomic)
//   RefCell<T>   "interior mutability": borrow rules checked at RUNTIME
//
// All are freed automatically via Drop — no `delete`, no garbage collector.
// ============================================================
use std::cell::RefCell;
use std::rc::{Rc, Weak};

// ---------- Box: needed for recursive types ----------
// A type can't contain itself directly (infinite size), but it CAN contain a
// pointer to itself. A cons list:
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(value, rest) => value + rest.sum(),
            Nil => 0,
        }
    }
}

// A binary tree node: Option<Box<...>> is the classic owned-tree shape.
#[derive(Debug)]
struct Tree {
    value: i32,
    left: Option<Box<Tree>>,
    right: Option<Box<Tree>>,
}

impl Tree {
    fn new(value: i32) -> Self {
        Tree {
            value,
            left: None,
            right: None,
        }
    }

    fn insert(&mut self, value: i32) {
        let slot = if value < self.value {
            &mut self.left
        } else {
            &mut self.right
        };
        match slot {
            Some(child) => child.insert(value),
            None => *slot = Some(Box::new(Tree::new(value))),
        }
    }

    fn in_order(&self, out: &mut Vec<i32>) {
        if let Some(l) = &self.left {
            l.in_order(out);
        }
        out.push(self.value);
        if let Some(r) = &self.right {
            r.in_order(out);
        }
    }
}

// ---------- Rc + RefCell: shared, mutable data (single thread) ----------
#[derive(Debug)]
struct Node {
    name: String,
    // `Weak` doesn't keep the parent alive -> avoids reference cycles (memory leaks).
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    // ---------- Box ----------
    let boxed = Box::new(5); // an i32 on the heap
    println!("boxed = {boxed}, doubled = {}", *boxed * 2);

    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("list = {list:?}, sum = {}", list.sum());

    let mut tree = Tree::new(50);
    for v in [30, 70, 20, 40, 60, 80] {
        tree.insert(v);
    }
    let mut sorted = Vec::new();
    tree.in_order(&mut sorted);
    println!("tree in order = {sorted:?}");

    // ---------- Rc: shared ownership ----------
    let shared = Rc::new(String::from("shared data"));
    println!("count after create = {}", Rc::strong_count(&shared));
    let a = Rc::clone(&shared); // cheap: bumps a counter, doesn't copy the String
    {
        let b = Rc::clone(&shared);
        println!("count with a and b = {} ({b})", Rc::strong_count(&shared));
    } // b dropped -> count goes down
    println!(
        "count after b dropped = {} ({a})",
        Rc::strong_count(&shared)
    );

    // ---------- RefCell: interior mutability ----------
    // Normally you need `&mut` to mutate. RefCell lets you mutate through a
    // SHARED reference, enforcing the borrow rules at runtime (panics on violation).
    let counter = Rc::new(RefCell::new(0));
    let c1 = Rc::clone(&counter);
    let c2 = Rc::clone(&counter);
    *c1.borrow_mut() += 10;
    *c2.borrow_mut() += 5;
    println!("counter = {}", counter.borrow());

    // Two simultaneous borrow_mut() calls would PANIC at runtime:
    //   let _x = counter.borrow_mut();
    //   let _y = counter.borrow_mut(); // panics: already borrowed
    // Prefer compile-time checking (plain &mut) whenever you can; reach for
    // RefCell only when the structure of your data (graphs, observers, caches) needs it.
    match counter.try_borrow_mut() {
        Ok(_) => println!("try_borrow_mut succeeded"),
        Err(_) => println!("already borrowed"),
    }

    // ---------- a tree with parent links using Weak ----------
    let leaf = Rc::new(Node {
        name: "leaf".into(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    println!(
        "leaf parent before = {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name.clone())
    );

    let branch = Rc::new(Node {
        name: "branch".into(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!(
        "leaf parent after  = {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name.clone())
    );
    println!(
        "branch: strong = {}, weak = {}; leaf: strong = {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch),
        Rc::strong_count(&leaf)
    );
    println!("branch has {} child(ren)", branch.children.borrow().len());
}

// TRY THIS
//   1. Uncomment the double `borrow_mut()` lines and read the runtime panic.
//   2. Make `parent` a `RefCell<Rc<Node>>` mentally: the cycle would leak. That
//      is what Weak prevents.
//
// EXERCISE
//   Add `fn height(&self) -> usize` to Tree (a single node has height 1).
//
// NEXT: 17_concurrency — fearless concurrency with threads and channels.
