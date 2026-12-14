//! One error type for the whole program.
//!
//! `thiserror` writes the boring `Display` / `Error` / `From` impls for us
//! (compare with the hand-written version in lesson 11).

use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TaskError {
    /// `#[from]` generates `impl From<io::Error> for TaskError`,
    /// which is what lets `?` convert the error automatically.
    #[error("could not read or write the task file: {0}")]
    Io(#[from] io::Error),

    #[error("the task file is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("no task with id {0}")]
    NotFound(u32),

    #[error("a task description cannot be empty")]
    EmptyDescription,
}
