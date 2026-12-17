//! `todo-desktop [path/to/todos.json]`; the default is `todos.json` in the
//! current directory, as in TodoApp.spec.md.

use ferroui_view::prelude::*;
use std::path::PathBuf;
use todo_desktop::{app, capture_if_asked, Model};

fn main() {
    let file = std::env::args_os().nth(1).map(PathBuf::from).unwrap_or_else(|| todo_persistence::DEFAULT_FILE_NAME.into());
    launch_with(
        move || {
            let model = signal(Model::open(&file));
            window().title("TodoApp").width(560.0).height(560.0).child(app().model(Some(model))).into_element()
        },
        capture_if_asked,
    );
}
