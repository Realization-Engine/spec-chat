//! The TodoApp desktop host on FerroUI: one window with a title field, an Add
//! button, and per-item Complete and Delete actions. All list behavior lives
//! in `todo-domain`; this crate only composes it with JSON persistence.

pub mod model;
mod shot;
mod view;

pub use model::Model;
pub use shot::capture_if_asked;
pub use view::{app, App};
