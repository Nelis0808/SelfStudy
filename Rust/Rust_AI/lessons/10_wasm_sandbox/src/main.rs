// =============================================================================
// Lesson 10 - Sandboxing agent tools with WebAssembly (wasmtime)
// =============================================================================
// An AI agent decides WHICH tool to run and with WHAT arguments - and the model
// can be wrong, confused, or tricked by a malicious document ("prompt injection").
// Running tool code in your own process means a bad call can read secrets, burn
// CPU forever or eat all memory.
//
// WebAssembly (Wasm) gives a strong, portable box for untrusted code:
//
//   * no ambient authority: a module can only call functions YOU hand it
//   * fuel      -> a hard cap on how many instructions it may execute
//   * epochs    -> a wall-clock deadline that interrupts even a tight loop
//   * limits    -> a hard cap on how much memory it may grow to
//
// wasmtime is the reference Rust runtime for Wasm. In this lesson the "tools"
// are tiny modules written in the text format (WAT) so you can read them.
//
// Run it:
//     cargo run --release -p l10-wasm-sandbox        # first build takes ~4 minutes (Cranelift compiler)
//
// Status: verified offline in this kit (wasmtime 51.0.1).
// =============================================================================

// wasmtime 51 has its own `wasmtime::Error`/`Result` (no longer anyhow's).
use std::time::Duration;
use wasmtime::Result;
use wasmtime::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Trap};

/// Per-run state. The `limits` field is what caps memory growth.
struct Host {
    limits: StoreLimits,
    log: Vec<String>,
}

/// What happened when we ran a guest function.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Value(i32),
    OutOfFuel,
    TimedOut,
    /// The module could not even be set up (missing import, memory limit too small, ...).
    Rejected(String),
    Trapped(String),
}

/// Sandbox policy for one run.
pub struct Limits {
    pub fuel: u64,
    pub max_memory_bytes: usize,
    pub deadline: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            fuel: 1_000_000,
            max_memory_bytes: 1 << 20,
            deadline: Duration::from_millis(500),
        } // 1 MiB
    }
}

/// Compile `wat`, instantiate it inside a sandbox and call its exported function `func`.
pub fn run_guest(
    wat: &str,
    func: &str,
    args: (i32, i32),
    limits: &Limits,
) -> Result<(Outcome, Vec<String>)> {
    let mut cfg = Config::new();
    cfg.consume_fuel(true); // count instructions
    cfg.epoch_interruption(true); // allow interruption by a timer thread
    let engine = Engine::new(&cfg)?;

    let mut store = Store::new(
        &engine,
        Host {
            limits: StoreLimitsBuilder::new()
                .memory_size(limits.max_memory_bytes)
                .trap_on_grow_failure(false)
                .build(),
            log: vec![],
        },
    );
    store.limiter(|h| &mut h.limits);
    store.set_fuel(limits.fuel)?;
    store.set_epoch_deadline(1); // trap when the epoch counter advances once...

    // ...which a watchdog thread does after `deadline`.
    let watchdog_engine = engine.clone();
    let deadline = limits.deadline;
    std::thread::spawn(move || {
        std::thread::sleep(deadline);
        watchdog_engine.increment_epoch();
    });

    // The ONLY capability the guest gets: a `host.log(i32)` function. Nothing else exists for it -
    // no files, no network, no clock, no environment variables.
    let mut linker: Linker<Host> = Linker::new(&engine);
    linker.func_wrap(
        "host",
        "log",
        |mut caller: wasmtime::Caller<'_, Host>, value: i32| {
            caller.data_mut().log.push(format!("guest logged {value}"));
        },
    )?;

    let module = Module::new(&engine, wat)?;
    let instance = match linker.instantiate(&mut store, &module) {
        Ok(i) => i,
        Err(e) => {
            return Ok((
                Outcome::Rejected(first_line(&e.to_string())),
                store.into_data().log,
            ));
        }
    };
    let f = instance.get_typed_func::<(i32, i32), i32>(&mut store, func)?;
    let outcome = match f.call(&mut store, args) {
        Ok(v) => Outcome::Value(v),
        Err(e) => match e.downcast_ref::<Trap>() {
            Some(Trap::OutOfFuel) => Outcome::OutOfFuel,
            Some(Trap::Interrupt) => Outcome::TimedOut,
            _ => Outcome::Trapped(first_line(&e.to_string())),
        },
    };
    Ok((outcome, store.into_data().log))
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or(s).to_string()
}

// ----------------------------------------------------------------------------
// Four "tools". Read them - WAT is a stack machine in S-expression clothing.
// ----------------------------------------------------------------------------
/// A well-behaved tool: add two numbers and report the result through the one host function.
const GOOD_TOOL: &str = r#"
(module
  (import "host" "log" (func $log (param i32)))
  (func (export "run") (param i32 i32) (result i32)
    (local $sum i32)
    (local.set $sum (i32.add (local.get 0) (local.get 1)))
    (call $log (local.get $sum))
    (local.get $sum)))
"#;

/// A runaway tool: an infinite loop.
const LOOP_TOOL: &str = r#"
(module
  (func (export "run") (param i32 i32) (result i32)
    (loop $forever (br $forever))
    (i32.const 0)))
"#;

/// A greedy tool: starts with 1 page (64 KiB) and tries to grow by 1000 pages (~64 MB).
/// `memory.grow` returns -1 when the host refuses.
const GREEDY_TOOL: &str = r#"
(module
  (memory 1)
  (func (export "run") (param i32 i32) (result i32)
    (memory.grow (i32.const 1000))))
"#;

/// A nosy tool: it asks for file access (a WASI import) that we never provide.
const NOSY_TOOL: &str = r#"
(module
  (import "wasi_snapshot_preview1" "path_open"
    (func $open (param i32 i32 i32 i32 i32 i64 i64 i32 i32) (result i32)))
  (func (export "run") (param i32 i32) (result i32) (i32.const 0)))
"#;

fn main() -> Result<()> {
    let limits = Limits::default();
    println!(
        "Sandbox policy: {} fuel, {} KiB memory, {:?} deadline\n",
        limits.fuel,
        limits.max_memory_bytes / 1024,
        limits.deadline
    );

    for (name, wat, args, note) in [
        (
            "good tool  ",
            GOOD_TOOL,
            (19, 23),
            "returns 42 and logs through the one allowed host function",
        ),
        (
            "loop tool  ",
            LOOP_TOOL,
            (0, 0),
            "stopped by the instruction budget (fuel)",
        ),
        (
            "greedy tool",
            GREEDY_TOOL,
            (0, 0),
            "memory.grow returns -1: the host said no",
        ),
        (
            "nosy tool  ",
            NOSY_TOOL,
            (0, 0),
            "cannot even be instantiated: it imports a capability we never gave it",
        ),
    ] {
        let (outcome, log) = run_guest(wat, "run", args, &limits)?;
        println!("{name} -> {outcome:?}");
        println!("              ({note})");
        for line in log {
            println!("              host saw: {line}");
        }
    }

    // Wall-clock protection: give the loop plenty of fuel but a short deadline.
    let slow = Limits {
        fuel: u64::MAX / 2,
        deadline: Duration::from_millis(100),
        ..Limits::default()
    };
    let t = std::time::Instant::now();
    let (outcome, _) = run_guest(LOOP_TOOL, "run", (0, 0), &slow)?;
    println!(
        "\nloop tool with unlimited fuel but a 100 ms deadline -> {outcome:?} after {:?}",
        t.elapsed()
    );

    println!(
        "\nTakeaway: the agent loop (lesson 08) decides WHAT to run; the sandbox decides what a run is ALLOWED to do."
    );
    println!("NEXT: lesson 11 - calling Rust from Python (PyO3 + maturin).");
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Give GOOD_TOOL only 5 fuel. How many instructions does it really need? (`store.get_fuel()` after the call.)
//   * Raise `max_memory_bytes` to 100 MB and watch GREEDY_TOOL succeed (it returns the old size, 1 page).
//   * Write a Rust tool, compile with `cargo build --target wasm32-unknown-unknown`, and run that .wasm here
//     (needs `rustup target add wasm32-unknown-unknown` - not verified in this kit).
//   * Look at the WASI + component-model support in wasmtime for tools that need files or HTTP *with permission*.
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_tool_returns_sum_and_logs() {
        let (o, log) = run_guest(GOOD_TOOL, "run", (19, 23), &Limits::default()).unwrap();
        assert_eq!(o, Outcome::Value(42));
        assert_eq!(log, vec!["guest logged 42"]);
    }

    #[test]
    fn infinite_loop_runs_out_of_fuel() {
        let (o, _) = run_guest(LOOP_TOOL, "run", (0, 0), &Limits::default()).unwrap();
        assert_eq!(o, Outcome::OutOfFuel);
    }

    #[test]
    fn deadline_interrupts_even_with_unlimited_fuel() {
        let l = Limits {
            fuel: u64::MAX / 2,
            deadline: Duration::from_millis(50),
            ..Limits::default()
        };
        let (o, _) = run_guest(LOOP_TOOL, "run", (0, 0), &l).unwrap();
        assert_eq!(o, Outcome::TimedOut);
    }

    #[test]
    fn memory_growth_is_refused() {
        let (o, _) = run_guest(GREEDY_TOOL, "run", (0, 0), &Limits::default()).unwrap();
        assert_eq!(o, Outcome::Value(-1));
    }

    #[test]
    fn memory_growth_allowed_with_bigger_limit() {
        let l = Limits {
            max_memory_bytes: 100 << 20,
            ..Limits::default()
        };
        let (o, _) = run_guest(GREEDY_TOOL, "run", (0, 0), &l).unwrap();
        assert_eq!(o, Outcome::Value(1)); // memory.grow returns the previous size in pages
    }

    #[test]
    fn module_importing_unprovided_capability_is_rejected() {
        let (o, _) = run_guest(NOSY_TOOL, "run", (0, 0), &Limits::default()).unwrap();
        assert!(
            matches!(o, Outcome::Rejected(ref m) if m.contains("path_open") || m.contains("unknown import")),
            "{o:?}"
        );
    }
}
