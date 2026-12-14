//! Library half of the task manager: data model, storage and errors.
//! `main.rs` is only a thin command-line wrapper around this.

pub mod error;
pub mod store;
pub mod task;

pub use error::TaskError;
pub use task::{Priority, Task, TaskList};
