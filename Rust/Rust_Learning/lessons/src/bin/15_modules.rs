// ============================================================
// Lesson 15 — Modules & visibility
//
// RUN: cargo run -p lessons --bin 15_modules
//
// Everything is PRIVATE by default. `pub` opens an item to the parent/outside.
// Modules (`mod`) form a tree, like namespaces in C++ or packages in Java.
//
// Terminology:
//   package  — what Cargo builds (has a Cargo.toml)
//   crate    — one compilation unit (a library or a binary)
//   module   — a namespace inside a crate
//
// File-based modules: `mod bank;` in main.rs would load `bank.rs` or
// `bank/mod.rs`. For a single-file lesson we write the modules inline;
// project-task-manager shows the multi-file version.
// ============================================================

mod bank {
    // `pub` struct, but its field is private: outsiders can't set the balance
    // directly, so the invariants stay inside this module. (Encapsulation.)
    pub struct Account {
        owner: String,
        balance: i64, // private
    }

    impl Account {
        pub fn open(owner: &str) -> Self {
            Account {
                owner: owner.to_string(),
                balance: 0,
            }
        }

        pub fn deposit(&mut self, amount: i64) -> Result<(), String> {
            if amount <= 0 {
                return Err("deposit must be positive".into());
            }
            self.balance += amount;
            Ok(())
        }

        pub fn withdraw(&mut self, amount: i64) -> Result<(), String> {
            if validate(amount, self.balance).is_err() {
                return Err(format!("cannot withdraw {amount} from {}", self.balance));
            }
            self.balance -= amount;
            Ok(())
        }

        pub fn balance(&self) -> i64 {
            self.balance
        }

        pub fn owner(&self) -> &str {
            &self.owner
        }
    }

    // Private helper: invisible outside `bank`, but visible to the code above
    // because child items can see their ancestors' private items.
    fn validate(amount: i64, balance: i64) -> Result<(), ()> {
        if amount > 0 && amount <= balance {
            Ok(())
        } else {
            Err(())
        }
    }

    // Nested module + `pub(crate)` (visible anywhere in this crate only).
    pub mod reports {
        pub(crate) fn summary(acc: &super::Account) -> String {
            // `super::` refers to the parent module.
            format!("{} has {} cents", acc.owner, acc.balance)
        }
    }
}

mod geometry {
    pub const ORIGIN: (f64, f64) = (0.0, 0.0);

    pub fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
    }
}

// `use` brings names into scope (like `using` in C++ / `import` in Java/Python).
use bank::Account;
use bank::reports::summary;
use geometry::{ORIGIN, distance as dist}; // rename with `as`
use std::collections::HashMap as Map; // also works for std items

fn main() {
    let mut acc = Account::open("Ana");
    acc.deposit(500).unwrap();
    println!("{}", summary(&acc));

    match acc.withdraw(900) {
        Ok(()) => println!("withdrawn"),
        Err(e) => println!("refused: {e}"),
    }
    acc.withdraw(200).unwrap();
    println!("{}'s balance: {}", acc.owner(), acc.balance());

    // acc.balance = 1_000_000;        // <- ERROR: field `balance` is private
    // bank::validate(1, 1);           // <- ERROR: function `validate` is private

    println!("distance = {}", dist(ORIGIN, (3.0, 4.0)));

    let mut m: Map<&str, i32> = Map::new();
    m.insert("k", 1);
    println!("{m:?}");

    // Full paths always work without `use`:
    println!("{}", geometry::distance((1.0, 1.0), (1.0, 4.0)));
}

// TRY THIS
//   1. Uncomment the two ERROR lines and read how Rust reports privacy violations.
//   2. Make `balance` pub and notice you've broken the invariant guard.
//
// EXERCISE
//   Create a `mod temperature` with `pub fn c_to_f` and `pub fn f_to_c`,
//   plus a private rounding helper used by both.
//
// NEXT: 16_smart_pointers — Box, Rc and RefCell.
