//! Command-line front end. Run `taskmanager --help` for usage.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use project_task_manager::{Priority, TaskError, TaskList, store};

#[derive(Parser)]
#[command(
    name = "taskmanager",
    version,
    about = "A tiny to-do list stored in a JSON file"
)]
struct Cli {
    /// Where the tasks are stored (or set TASKMANAGER_FILE).
    #[arg(
        long,
        short,
        global = true,
        env = "TASKMANAGER_FILE",
        default_value = "tasks.json"
    )]
    file: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a new task
    Add {
        /// What needs to be done
        description: String,
        /// How urgent it is
        #[arg(long, short, value_enum, default_value_t = Priority::Medium)]
        priority: Priority,
    },
    /// Show tasks (open ones first, high priority first)
    List {
        /// Also show finished tasks
        #[arg(long, short)]
        all: bool,
    },
    /// Mark a task as done
    Done {
        /// The task id shown by `list`
        id: u32,
    },
    /// Delete a task
    Remove {
        /// The task id shown by `list`
        id: u32,
    },
    /// Delete all finished tasks
    ClearDone,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // Errors go to stderr and give a non-zero exit code, like any Unix tool.
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// All the real work. Returning `Result` lets every step use `?`.
fn run(cli: Cli) -> Result<(), TaskError> {
    let mut list = store::load(&cli.file)?;

    match cli.command {
        Command::Add {
            description,
            priority,
        } => {
            let id = list.add(&description, priority)?;
            store::save(&cli.file, &list)?;
            println!("Added task #{id}");
        }
        Command::List { all } => print_list(&list, all),
        Command::Done { id } => {
            if list.complete(id)? {
                println!("Task #{id} marked as done");
            } else {
                println!("Task #{id} was already done");
            }
            store::save(&cli.file, &list)?;
        }
        Command::Remove { id } => {
            let removed = list.remove(id)?;
            store::save(&cli.file, &list)?;
            println!("Removed: {}", removed.description);
        }
        Command::ClearDone => {
            let n = list.clear_done();
            store::save(&cli.file, &list)?;
            println!("Removed {n} finished task(s)");
        }
    }
    Ok(())
}

fn print_list(list: &TaskList, include_done: bool) {
    let tasks = list.view(include_done);
    if tasks.is_empty() {
        println!("No tasks. Add one with: taskmanager add \"something\"");
        return;
    }
    for task in tasks {
        println!("{task}");
    }
}
