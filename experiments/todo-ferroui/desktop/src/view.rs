use crate::model::Model;
use ferroui_base::input::Key as KeyCode;
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::{FontWeight, TextDecorations, TextWrapping};
use ferroui_view::prelude::*;
use todo_domain::TodoItem;

#[component(rerender)]
pub fn App(model: Option<Signal<Model>>) -> Element {
    let model = use_hook(move || model.unwrap_or_else(|| signal(Model::open("todos.json".as_ref()))));
    let draft = use_signal(String::new);
    let (items, error, ready) = model.with(|m| (m.items(), m.error().map(str::to_owned), m.is_ready()));

    let add = move || {
        let title = draft.get_untracked();
        batch(|| {
            let mut added = false;
            model.update(|m| added = m.add(&title));
            if added {
                draft.set(String::new());
            }
        });
    };
    let remaining = items.iter().filter(|item| !item.is_completed).count();

    rsx! {
        Border { padding: (16.0, 24.0),
            StackPanel { max_width: 560.0, spacing: 10.0,
                TextBlock { name: "Header", text: "TodoApp", font_size: 36.0, font_weight: FontWeight::SemiBold }
                Grid { column_definitions: [star(1.0), auto()],
                    TextBox { name: "NewTitle", placeholder_text: "What needs to be done?", text: draft.two_way(),
                        is_enabled: ready, margin: (0.0, 0.0, 8.0, 0.0),
                        on_key_down: move |e| {
                            if e.key == KeyCode::Return {
                                e.set_handled(true);
                                add();
                            }
                        } }
                    Button { name: "Add", Grid.column: 1, is_enabled: ready, on_click: move |_| add(), "Add" }
                }
                if let Some(message) = error {
                    TextBlock { name: "Error", text: message, foreground: rgb(0xC42B1C), text_wrapping: TextWrapping::Wrap }
                }
                StackPanel { name: "Items", spacing: 2.0,
                    for item in items {
                        TodoRow { key: item.id, item, model }
                    }
                }
                TextBlock { name: "Remaining", text: format!("{remaining} of {} not done", model.with(|m| m.items().len())),
                    font_size: 12.0, opacity: 0.7, horizontal_alignment: HorizontalAlignment::Right }
            }
        }
    }
}

/// CompleteItem has no inverse in the spec, so a completed item's check box
/// is disabled rather than allowing it to be unchecked.
#[component(rerender)]
fn TodoRow(item: TodoItem, model: Signal<Model>) -> Element {
    let id = item.id;
    let completed = item.is_completed;
    rsx! {
        Grid { name: format!("Todo-{id}"), column_definitions: [auto(), auto(), star(1.0), auto()], min_height: 40.0,
            CheckBox { name: format!("Done-{id}"), is_checked: completed, is_enabled: !completed, min_width: 0.0,
                vertical_alignment: VerticalAlignment::Center, margin: (0.0, 0.0, 8.0, 0.0),
                on_click: move |_| model.update(|m| m.complete(id)) }
            TextBlock { Grid.column: 1, text: format!("#{id}"), opacity: 0.6, vertical_alignment: VerticalAlignment::Center,
                margin: (0.0, 0.0, 8.0, 0.0) }
            TextBlock { name: format!("Title-{id}"), Grid.column: 2, text: item.title.clone(), font_size: 16.0,
                vertical_alignment: VerticalAlignment::Center, opacity: if completed { 0.5 } else { 1.0 },
                text_decorations: if completed { Some(TextDecorations::strikethrough()) } else { None } }
            Button { name: format!("Delete-{id}"), Grid.column: 3, vertical_alignment: VerticalAlignment::Center,
                on_click: move |_| model.update(|m| m.delete(id)), "Delete" }
        }
    }
}
