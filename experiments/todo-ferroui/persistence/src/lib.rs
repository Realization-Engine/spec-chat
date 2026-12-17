//! JSON file persistence for TodoApp (TodoApp.spec.md: Persistence,
//! JsonFileSingleLocation). All file IO is confined to [`JsonTodoRepository`].
//! The document shape matches the .NET `JsonTodoRepository`, so either host
//! can read a file the other wrote.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use todo_domain::{TodoError, TodoItem, TodoRepository, TodoState};

pub const DEFAULT_FILE_NAME: &str = "todos.json";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct StoredItem {
    id: i64,
    title: String,
    is_completed: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct StoredState {
    last_id: i64,
    items: Vec<StoredItem>,
}

pub struct JsonTodoRepository {
    file: PathBuf,
}

impl JsonTodoRepository {
    /// Relative paths resolve against the current directory.
    pub fn new(path: impl AsRef<Path>) -> Result<Self, TodoError> {
        let path = path.as_ref();
        let file = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().map_err(storage)?.join(path)
        };
        Ok(Self { file })
    }

    pub fn in_current_directory() -> Result<Self, TodoError> {
        Self::new(DEFAULT_FILE_NAME)
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    fn invalid(&self) -> TodoError {
        TodoError::Storage(format!("Invalid todo list in '{}'.", self.file.display()))
    }

    fn write(&self, state: &TodoState) -> Result<(), TodoError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let stored = StoredState {
            last_id: state.last_id.into(),
            items: state
                .items
                .iter()
                .map(|item| StoredItem { id: item.id.into(), title: item.title.clone(), is_completed: item.is_completed })
                .collect(),
        };
        let json = serde_json::to_vec_pretty(&stored).map_err(storage)?;
        let temp = self.file.with_file_name(format!(
            "{}.{}.{}.tmp",
            self.file.file_name().and_then(|name| name.to_str()).unwrap_or(DEFAULT_FILE_NAME),
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let result = (|| {
            let mut out = OpenOptions::new().write(true).create_new(true).open(&temp)?;
            out.write_all(&json)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&temp, &self.file)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result.map_err(storage)
    }
}

impl TodoRepository for JsonTodoRepository {
    fn load(&self) -> Result<TodoState, TodoError> {
        let bytes = match fs::read(&self.file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let empty = TodoState::default();
                self.write(&empty)?;
                return Ok(empty);
            }
            Err(error) => return Err(storage(error)),
        };
        let stored: StoredState = serde_json::from_slice(&bytes).map_err(|_| self.invalid())?;
        let last_id = u32::try_from(stored.last_id).map_err(|_| self.invalid())?;
        let mut ids = HashSet::new();
        let mut items = Vec::with_capacity(stored.items.len());
        for item in stored.items {
            let id = u32::try_from(item.id).map_err(|_| self.invalid())?;
            if id == 0 || id > last_id || !ids.insert(id) || item.title.trim().is_empty() {
                return Err(self.invalid());
            }
            items.push(TodoItem { id, title: item.title, is_completed: item.is_completed });
        }
        Ok(TodoState { last_id, items })
    }

    fn save(&self, state: &TodoState) -> Result<(), TodoError> {
        self.write(state)
    }
}

fn storage(error: impl std::fmt::Display) -> TodoError {
    TodoError::Storage(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use todo_domain::TodoService;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("todo-ferroui-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn load_missing_file_creates_empty_list() {
        let dir = TempDir::new("missing");
        let repository = JsonTodoRepository::new(dir.0.join("todos.json")).unwrap();
        assert_eq!(repository.load().unwrap(), TodoState::default());
        assert!(repository.file().exists());
    }

    #[test]
    fn items_and_last_id_survive_restart() {
        let dir = TempDir::new("restart");
        let file = dir.0.join("todos.json");
        {
            let mut todos = TodoService::new(JsonTodoRepository::new(&file).unwrap()).unwrap();
            let first = todos.add_item("Buy milk").unwrap();
            todos.complete_item(first.id).unwrap();
            let second = todos.add_item("Walk dog").unwrap();
            todos.delete_item(second.id).unwrap();
        }
        let mut todos = TodoService::new(JsonTodoRepository::new(&file).unwrap()).unwrap();
        assert_eq!(todos.list_items(), [TodoItem { id: 1, title: "Buy milk".into(), is_completed: true }]);
        assert_eq!(todos.add_item("Next").unwrap().id, 3);
        let leftovers = fs::read_dir(&dir.0).unwrap().filter(|entry| {
            entry.as_ref().unwrap().path().extension().is_some_and(|extension| extension == "tmp")
        });
        assert_eq!(leftovers.count(), 0);
    }

    #[test]
    fn load_reads_dotnet_document_shape() {
        let dir = TempDir::new("dotnet");
        let file = dir.0.join("todos.json");
        fs::write(&file, r#"{ "LastId": 4, "Items": [ { "Id": 2, "Title": "From .NET", "IsCompleted": false } ] }"#)
            .unwrap();
        let state = JsonTodoRepository::new(&file).unwrap().load().unwrap();
        assert_eq!(state.last_id, 4);
        assert_eq!(state.items[0].title, "From .NET");
    }

    #[test]
    fn load_rejects_invalid_documents() {
        let dir = TempDir::new("invalid");
        let file = dir.0.join("todos.json");
        for document in [
            "not json",
            r#"{ "LastId": 1, "Items": [ { "Id": 2, "Title": "above last", "IsCompleted": false } ] }"#,
            r#"{ "LastId": 2, "Items": [ { "Id": 1, "Title": "a", "IsCompleted": false }, { "Id": 1, "Title": "b", "IsCompleted": false } ] }"#,
            r#"{ "LastId": 1, "Items": [ { "Id": 1, "Title": " ", "IsCompleted": false } ] }"#,
            r#"{ "LastId": -1, "Items": [] }"#,
        ] {
            fs::write(&file, document).unwrap();
            let error = JsonTodoRepository::new(&file).unwrap().load().unwrap_err();
            assert!(matches!(error, TodoError::Storage(ref message) if message.starts_with("Invalid todo list")), "{document}");
        }
    }
}
