//! PizzaShop.Client: a FerroUI desktop client over the PizzaShop API.

pub mod api;
mod shot;
pub mod state;
mod view;

pub use shot::capture_if_asked;
pub use view::{app, App};
