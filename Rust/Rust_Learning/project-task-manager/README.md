# Example project: Task Manager (Rust)

A tiny command-line to-do list that stores its tasks in a JSON file. It is the
Rust twin of `C++/project-task-manager`, but a step further: real argument
parsing, saving to disk, proper error handling and tests.

## What it demonstrates

| Concept | Where |
|---|---|
| Splitting a program into a **library + thin binary** | `src/lib.rs` vs `src/main.rs` |
| Modules and visibility (`pub`, `mod`, `use`) | `src/lib.rs`, `src/task.rs` |
| Structs, enums and `impl` blocks | `Task`, `TaskList`, `Priority` in `src/task.rs` |
| `Vec` and iterator chains (`filter`, `retain`, `sort_by_key`) | `TaskList::view`, `clear_done` |
| Ownership: `remove` moves the task out to the caller | `TaskList::remove` |
| `Result`, the `?` operator and a custom error enum | `src/error.rs` (uses **thiserror**) |
| Reading/writing files, atomic save via temp file + rename | `src/store.rs` |
| JSON with **serde** (`#[derive(Serialize, Deserialize)]`) | `src/task.rs`, `src/store.rs` |
| Command-line parsing with **clap** (derive API, subcommands, enums, env var) | `src/main.rs` |
| Exit codes and stderr like a real Unix tool | `fn main() -> ExitCode` |
| Unit tests (`#[cfg(test)]`) and integration tests that run the real binary | `src/*.rs`, `tests/cli.rs` |

## Building & running

All commands are run from the `Rust/` folder (the workspace root).

```bash
# build + run (arguments after `--` go to the program, not to cargo)
cargo run -p project-task-manager -- add "Learn ownership" --priority high
cargo run -p project-task-manager -- add "Read the Book chapter 4"
cargo run -p project-task-manager -- list
cargo run -p project-task-manager -- done 1
cargo run -p project-task-manager -- list --all
cargo run -p project-task-manager -- remove 2
cargo run -p project-task-manager -- clear-done
cargo run -p project-task-manager -- --help
```

By default tasks are stored in `tasks.json` in the current folder. Use another
file with `--file my-tasks.json` or `export TASKMANAGER_FILE=~/todo.json`
(PowerShell: `$env:TASKMANAGER_FILE = "$HOME\todo.json"`).

Install it as a normal command (puts `taskmanager` in `~/.cargo/bin`):

```bash
cargo install --path project-task-manager
taskmanager add "now it works from anywhere"
```

## Tests

```bash
cargo test -p project-task-manager
```

* Unit tests live next to the code in `src/task.rs` and `src/store.rs`.
* `tests/cli.rs` starts the compiled binary with a temporary file and checks
  its output, error messages and exit codes. The temp file is cleaned up by a
  `Drop` guard (RAII — see lesson 05), even when an assertion fails.

## Try extending it

Small, self-contained next steps, roughly in order of difficulty:

1. Add an `edit <id> "new text"` command.
2. Add a `due` date (`Option<String>` first; later try the `chrono` crate) and
   sort by it in `list`.
3. Add `--priority` filtering: `list --priority high`.
4. Add tags (`Vec<String>`) and `list --tag work`.
5. Replace the JSON file with SQLite using the `rusqlite` crate.
6. Print the list as a coloured table (`comfy-table` + `owo-colors`).
7. Turn the library into a tiny HTTP API with `axum` (a good first async project).
