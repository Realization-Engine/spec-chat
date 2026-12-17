//! The state the window shows: the domain service plus the last error. It has
//! no FerroUI types so its behavior is testable without a window.

use std::path::Path;
use todo_domain::{TodoError, TodoItem, TodoRepository, TodoService};
use todo_persistence::JsonTodoRepository;

pub struct Model<R: TodoRepository = JsonTodoRepository> {
    todos: Option<TodoService<R>>,
    error: Option<String>,
}

impl Model<JsonTodoRepository> {
    /// A list that cannot be loaded leaves the window read-only with the
    /// error shown, rather than overwriting the file.
    pub fn open(file: &Path) -> Self {
        Self::from_result(JsonTodoRepository::new(file).and_then(TodoService::new))
    }
}

impl<R: TodoRepository> Model<R> {
    pub fn from_result(todos: Result<TodoService<R>, TodoError>) -> Self {
        match todos {
            Ok(todos) => Self { todos: Some(todos), error: None },
            Err(error) => Self { todos: None, error: Some(error.to_string()) },
        }
    }

    pub fn is_ready(&self) -> bool {
        self.todos.is_some()
    }

    pub fn items(&self) -> Vec<TodoItem> {
        self.todos.as_ref().map(|todos| todos.list_items().to_vec()).unwrap_or_default()
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Returns whether the item was added, so the caller can clear its field.
    pub fn add(&mut self, title: &str) -> bool {
        self.apply(|todos| todos.add_item(title).map(|_| ()))
    }

    pub fn complete(&mut self, id: u32) {
        self.apply(|todos| todos.complete_item(id).map(|_| ()));
    }

    pub fn delete(&mut self, id: u32) {
        self.apply(|todos| todos.delete_item(id).map(|_| ()));
    }

    fn apply(&mut self, operation: impl FnOnce(&mut TodoService<R>) -> Result<(), TodoError>) -> bool {
        let Some(todos) = self.todos.as_mut() else { return false };
        match operation(todos) {
            Ok(()) => {
                self.error = None;
                true
            }
            Err(error) => {
                self.error = Some(error.to_string());
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_file(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("todo-desktop-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("todos.json")
    }

    #[test]
    fn add_complete_restart_delete_never_reuses_id() {
        let file = temp_file("acceptance");
        let mut model = Model::open(&file);
        assert!(model.add("Buy milk"));
        model.complete(1);

        let mut model = Model::open(&file);
        assert_eq!(model.items(), [TodoItem { id: 1, title: "Buy milk".into(), is_completed: true }]);
        model.delete(1);
        assert!(model.add("Walk dog"));
        assert_eq!(model.items()[0].id, 2);
        assert_eq!(model.error(), None);
        let _ = fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn blank_title_shows_error_and_is_cleared_by_next_success() {
        let file = temp_file("blank");
        let mut model = Model::open(&file);
        assert!(!model.add("  "));
        assert_eq!(model.error(), Some("A todo needs a title."));
        assert!(model.add("ok"));
        assert_eq!(model.error(), None);
        let _ = fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn invalid_file_is_reported_read_only_and_left_untouched() {
        let file = temp_file("invalid");
        fs::write(&file, "not json").unwrap();
        let mut model = Model::open(&file);
        assert!(!model.is_ready());
        assert!(model.error().unwrap().starts_with("Todo storage failed: Invalid todo list"));
        assert!(!model.add("ignored"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "not json");
        let _ = fs::remove_dir_all(file.parent().unwrap());
    }
}
