//! TodoApp domain logic (TodoApp.spec.md: AddItem, CompleteItem, DeleteItem,
//! ListItems, IdNeverReused). No IO and no user interface: storage is reached
//! only through [`TodoRepository`].

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodoItem {
    pub id: u32,
    pub title: String,
    pub is_completed: bool,
}

/// `last_id` is the highest ID ever assigned; it is persisted so deleted IDs
/// are never reused, even after a restart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TodoState {
    pub last_id: u32,
    pub items: Vec<TodoItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TodoError {
    EmptyTitle,
    InvalidId,
    IdExhausted,
    Storage(String),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::EmptyTitle => f.write_str("A todo needs a title."),
            TodoError::InvalidId => f.write_str("A todo ID must be positive."),
            TodoError::IdExhausted => f.write_str("No more todo IDs are available."),
            TodoError::Storage(message) => write!(f, "Todo storage failed: {message}"),
        }
    }
}

impl std::error::Error for TodoError {}

pub trait TodoRepository {
    fn load(&self) -> Result<TodoState, TodoError>;
    fn save(&self, state: &TodoState) -> Result<(), TodoError>;
}

/// The in-memory state changes only after the repository accepts the new
/// state, so a failed save leaves the list as it was.
pub struct TodoService<R: TodoRepository> {
    repository: R,
    state: TodoState,
}

impl<R: TodoRepository> TodoService<R> {
    pub fn new(repository: R) -> Result<Self, TodoError> {
        let state = repository.load()?;
        Ok(Self { repository, state })
    }

    pub fn list_items(&self) -> &[TodoItem] {
        &self.state.items
    }

    pub fn add_item(&mut self, title: &str) -> Result<TodoItem, TodoError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
        let id = self.state.last_id.checked_add(1).ok_or(TodoError::IdExhausted)?;
        let item = TodoItem { id, title: title.to_owned(), is_completed: false };
        let mut items = self.state.items.clone();
        items.push(item.clone());
        self.commit(TodoState { last_id: id, items })?;
        Ok(item)
    }

    /// Returns `Ok(false)` when no item has the ID.
    pub fn complete_item(&mut self, id: u32) -> Result<bool, TodoError> {
        Self::check_id(id)?;
        let Some(item) = self.state.items.iter().find(|item| item.id == id) else {
            return Ok(false);
        };
        if !item.is_completed {
            let items = self
                .state
                .items
                .iter()
                .map(|item| TodoItem { is_completed: item.is_completed || item.id == id, ..item.clone() })
                .collect();
            self.commit(TodoState { last_id: self.state.last_id, items })?;
        }
        Ok(true)
    }

    /// Returns `Ok(false)` when no item has the ID.
    pub fn delete_item(&mut self, id: u32) -> Result<bool, TodoError> {
        Self::check_id(id)?;
        let items: Vec<TodoItem> = self.state.items.iter().filter(|item| item.id != id).cloned().collect();
        if items.len() == self.state.items.len() {
            return Ok(false);
        }
        self.commit(TodoState { last_id: self.state.last_id, items })?;
        Ok(true)
    }

    fn check_id(id: u32) -> Result<(), TodoError> {
        if id == 0 { Err(TodoError::InvalidId) } else { Ok(()) }
    }

    fn commit(&mut self, next: TodoState) -> Result<(), TodoError> {
        self.repository.save(&next)?;
        self.state = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone, Default)]
    struct MemoryRepository {
        stored: Rc<RefCell<TodoState>>,
        fail_saves: Rc<RefCell<bool>>,
    }

    impl TodoRepository for MemoryRepository {
        fn load(&self) -> Result<TodoState, TodoError> {
            Ok(self.stored.borrow().clone())
        }

        fn save(&self, state: &TodoState) -> Result<(), TodoError> {
            if *self.fail_saves.borrow() {
                return Err(TodoError::Storage("disk full".into()));
            }
            *self.stored.borrow_mut() = state.clone();
            Ok(())
        }
    }

    fn service() -> (TodoService<MemoryRepository>, MemoryRepository) {
        let repository = MemoryRepository::default();
        (TodoService::new(repository.clone()).unwrap(), repository)
    }

    #[test]
    fn add_item_blank_title_is_rejected() {
        let (mut todos, repository) = service();
        assert_eq!(todos.add_item("   "), Err(TodoError::EmptyTitle));
        assert_eq!(*repository.stored.borrow(), TodoState::default());
    }

    #[test]
    fn add_item_trims_title_and_assigns_positive_id() {
        let (mut todos, _) = service();
        let item = todos.add_item("  Buy milk ").unwrap();
        assert_eq!(item, TodoItem { id: 1, title: "Buy milk".into(), is_completed: false });
    }

    #[test]
    fn delete_item_last_id_is_never_reused_after_reload() {
        let (mut todos, repository) = service();
        todos.add_item("first").unwrap();
        let second = todos.add_item("second").unwrap();
        assert_eq!(todos.delete_item(second.id), Ok(true));

        let mut reloaded = TodoService::new(repository).unwrap();
        assert_eq!(reloaded.add_item("third").unwrap().id, 3);
    }

    #[test]
    fn complete_item_marks_only_that_item() {
        let (mut todos, _) = service();
        let first = todos.add_item("first").unwrap();
        todos.add_item("second").unwrap();
        assert_eq!(todos.complete_item(first.id), Ok(true));
        let done: Vec<bool> = todos.list_items().iter().map(|item| item.is_completed).collect();
        assert_eq!(done, [true, false]);
    }

    #[test]
    fn complete_and_delete_unknown_or_zero_id_report_without_change() {
        let (mut todos, _) = service();
        assert_eq!(todos.complete_item(9), Ok(false));
        assert_eq!(todos.delete_item(9), Ok(false));
        assert_eq!(todos.complete_item(0), Err(TodoError::InvalidId));
        assert_eq!(todos.delete_item(0), Err(TodoError::InvalidId));
    }

    #[test]
    fn add_item_failed_save_leaves_state_unchanged() {
        let (mut todos, repository) = service();
        todos.add_item("kept").unwrap();
        *repository.fail_saves.borrow_mut() = true;
        assert!(matches!(todos.add_item("lost"), Err(TodoError::Storage(_))));
        assert_eq!(todos.list_items().len(), 1);

        *repository.fail_saves.borrow_mut() = false;
        assert_eq!(todos.add_item("next").unwrap().id, 2);
    }
}
