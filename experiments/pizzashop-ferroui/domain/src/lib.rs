//! PizzaShop.Domain (PizzaShop.Domain.spec.md and the order and menu
//! contracts of PizzaShop.spec.md). Pure library: storage, payment,
//! notification and time are reached only through the traits in [`ports`].

pub mod analytics;
pub mod dates;
mod error;
pub mod model;
pub mod ports;
pub mod pricing;
pub mod service;

pub use error::DomainError;
pub use model::*;
pub use service::*;

#[cfg(test)]
mod tests;
