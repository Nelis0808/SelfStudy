//! Integration tests: run the REAL compiled binary against a temporary file.
//!
//! Files in `tests/` are compiled as separate crates that can only use the
//! public API — exactly like a user of your program would.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A throw-away file path that is deleted when the guard is dropped,
/// even if the test fails half-way (RAII, lesson 05).
struct TempFile(PathBuf);

impl TempFile {
    fn new(test_name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "taskmanager-it-{}-{test_name}.json",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        TempFile(path)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn run(file: &TempFile, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_taskmanager"))
        .arg("--file")
        .arg(&file.0)
        .args(args)
        // Make sure the developer's own env var can't leak into the test.
        .env_remove("TASKMANAGER_FILE")
        .output()
        .expect("failed to start taskmanager")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn add_list_done_remove_workflow() {
    let file = TempFile::new("workflow");

    let out = run(&file, &["add", "buy milk", "--priority", "low"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("Added task #1"));

    run(&file, &["add", "write report", "-p", "high"]);

    // High priority comes first.
    let listing = stdout(&run(&file, &["list"]));
    let report_pos = listing.find("write report").expect("report listed");
    let milk_pos = listing.find("buy milk").expect("milk listed");
    assert!(report_pos < milk_pos, "high priority first:\n{listing}");

    // Finish a task: it disappears from `list` but shows up with --all.
    assert!(run(&file, &["done", "2"]).status.success());
    let open = stdout(&run(&file, &["list"]));
    assert!(!open.contains("write report"));
    let all = stdout(&run(&file, &["list", "--all"]));
    assert!(all.contains("[x] #2"), "finished task shown:\n{all}");

    // Remove the other one.
    let out = run(&file, &["remove", "1"]);
    assert!(stdout(&out).contains("Removed: buy milk"));

    let out = run(&file, &["clear-done"]);
    assert!(stdout(&out).contains("Removed 1 finished task"));
    assert!(stdout(&run(&file, &["list", "--all"])).contains("No tasks"));
}

#[test]
fn unknown_id_fails_with_message_and_nonzero_exit() {
    let file = TempFile::new("unknown-id");
    let out = run(&file, &["done", "42"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("no task with id 42"));
}

#[test]
fn empty_description_is_rejected() {
    let file = TempFile::new("empty");
    let out = run(&file, &["add", "   "]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("cannot be empty"));
}

#[test]
fn corrupt_file_gives_a_helpful_error() {
    let file = TempFile::new("corrupt");
    fs::write(&file.0, "this is not json").unwrap();
    let out = run(&file, &["list"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("not valid JSON"));
}

#[test]
fn tasks_persist_between_runs() {
    let file = TempFile::new("persist");
    run(&file, &["add", "remember me"]);
    let saved = fs::read_to_string(&file.0).expect("file written");
    assert!(saved.contains("remember me"));
    assert!(stdout(&run(&file, &["list"])).contains("remember me"));
}
