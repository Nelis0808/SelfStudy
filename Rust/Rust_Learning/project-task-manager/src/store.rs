//! Loading and saving a [`TaskList`] as pretty-printed JSON.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::error::TaskError;
use crate::task::TaskList;

/// Read the task list from `path`.
/// A file that does not exist yet is NOT an error: it just means "no tasks yet".
pub fn load(path: &Path) -> Result<TaskList, TaskError> {
    match fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Ok(TaskList::default()),
        Ok(text) => Ok(serde_json::from_str(&text)?),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(TaskList::default()),
        Err(e) => Err(e.into()),
    }
}

/// Write the list to `path`. We write to a temporary file first and then rename
/// it over the real one, so a crash half-way never leaves a corrupt file behind.
pub fn save(path: &Path, list: &TaskList) -> Result<(), TaskError> {
    let json = serde_json::to_string_pretty(list)?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::Priority;

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "taskmanager-unit-{}-{name}.json",
            std::process::id()
        ))
    }

    #[test]
    fn missing_file_loads_as_empty_list() {
        let path = temp_path("missing");
        let _ = fs::remove_file(&path);
        assert!(load(&path).unwrap().is_empty());
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = temp_path("roundtrip");
        let mut list = TaskList::default();
        list.add("write a store", Priority::Medium).unwrap();
        save(&path, &list).unwrap();
        assert_eq!(load(&path).unwrap(), list);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn corrupt_file_is_a_json_error() {
        let path = temp_path("corrupt");
        fs::write(&path, "{ not json").unwrap();
        assert!(matches!(load(&path), Err(TaskError::Json(_))));
        fs::remove_file(&path).unwrap();
    }
}
