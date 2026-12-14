//! The data model: a [`Task`] and a [`TaskList`] that owns many of them.
//!
//! Nothing here touches the file system or the terminal, so it is easy to test.

use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::error::TaskError;

/// How urgent a task is. `ValueEnum` lets clap parse `--priority high`;
/// `Serialize`/`Deserialize` let serde store it in JSON as `"High"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ValueEnum)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub done: bool,
    pub priority: Priority,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.done { "x" } else { " " };
        write!(
            f,
            "[{mark}] #{:<3} {} ({})",
            self.id, self.description, self.priority
        )
    }
}

/// All tasks plus the counter used to hand out ids.
/// `next_id` is stored in the file so ids are never reused after a removal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskList {
    next_id: u32,
    tasks: Vec<Task>,
}

impl Default for TaskList {
    fn default() -> Self {
        TaskList {
            next_id: 1,
            tasks: Vec::new(),
        }
    }
}

impl TaskList {
    /// Add a task and return its new id.
    pub fn add(&mut self, description: &str, priority: Priority) -> Result<u32, TaskError> {
        let description = description.trim();
        if description.is_empty() {
            return Err(TaskError::EmptyDescription);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            description: description.to_string(),
            done: false,
            priority,
        });
        Ok(id)
    }

    /// Mark a task as done. Returns `true` if it was newly completed,
    /// `false` if it had already been done.
    pub fn complete(&mut self, id: u32) -> Result<bool, TaskError> {
        let task = self.find_mut(id)?;
        let newly_done = !task.done;
        task.done = true;
        Ok(newly_done)
    }

    /// Remove a task and hand it back to the caller (ownership moves out).
    pub fn remove(&mut self, id: u32) -> Result<Task, TaskError> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TaskError::NotFound(id))?;
        Ok(self.tasks.remove(index))
    }

    /// Delete every finished task; returns how many were removed.
    pub fn clear_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        before - self.tasks.len()
    }

    /// Tasks to display: open ones first, then by priority (high first), then by id.
    /// With `include_done == false`, finished tasks are hidden.
    pub fn view(&self, include_done: bool) -> Vec<&Task> {
        let mut shown: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| include_done || !t.done)
            .collect();
        shown.sort_by_key(|t| (t.done, std::cmp::Reverse(t.priority), t.id));
        shown
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    fn find_mut(&mut self, id: u32) -> Result<&mut Task, TaskError> {
        self.tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TaskError::NotFound(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_assigns_increasing_ids() {
        let mut list = TaskList::default();
        assert_eq!(list.add("first", Priority::Low).unwrap(), 1);
        assert_eq!(list.add("second", Priority::High).unwrap(), 2);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn add_trims_and_rejects_empty_descriptions() {
        let mut list = TaskList::default();
        assert!(matches!(
            list.add("   ", Priority::Low),
            Err(TaskError::EmptyDescription)
        ));
        list.add("  buy milk  ", Priority::Low).unwrap();
        assert_eq!(list.view(true)[0].description, "buy milk");
    }

    #[test]
    fn complete_reports_whether_it_changed_anything() {
        let mut list = TaskList::default();
        let id = list.add("write tests", Priority::Medium).unwrap();
        assert!(list.complete(id).unwrap());
        assert!(!list.complete(id).unwrap());
        assert!(matches!(list.complete(99), Err(TaskError::NotFound(99))));
    }

    #[test]
    fn remove_returns_the_task_and_never_reuses_ids() {
        let mut list = TaskList::default();
        let a = list.add("a", Priority::Low).unwrap();
        let removed = list.remove(a).unwrap();
        assert_eq!(removed.description, "a");
        assert!(list.is_empty());
        assert_eq!(list.add("b", Priority::Low).unwrap(), 2);
        assert!(matches!(list.remove(a), Err(TaskError::NotFound(1))));
    }

    #[test]
    fn view_sorts_open_first_then_priority() {
        let mut list = TaskList::default();
        let low = list.add("low", Priority::Low).unwrap();
        let high = list.add("high", Priority::High).unwrap();
        let done = list.add("done", Priority::High).unwrap();
        list.complete(done).unwrap();

        let ids: Vec<u32> = list.view(true).iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![high, low, done]);

        let open_ids: Vec<u32> = list.view(false).iter().map(|t| t.id).collect();
        assert_eq!(open_ids, vec![high, low]);
    }

    #[test]
    fn clear_done_removes_only_finished_tasks() {
        let mut list = TaskList::default();
        let a = list.add("a", Priority::Low).unwrap();
        list.add("b", Priority::Low).unwrap();
        list.complete(a).unwrap();
        assert_eq!(list.clear_done(), 1);
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn json_round_trip_keeps_everything() {
        let mut list = TaskList::default();
        list.add("persist me", Priority::High).unwrap();
        let json = serde_json::to_string(&list).unwrap();
        let back: TaskList = serde_json::from_str(&json).unwrap();
        assert_eq!(list, back);
    }
}
