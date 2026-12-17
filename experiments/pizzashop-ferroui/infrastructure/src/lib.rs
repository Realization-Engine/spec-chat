//! PizzaShop.Infrastructure (PizzaShop.Infrastructure.spec.md as amended by
//! decision-pizzashop-rust-realization.spec.md): SQLite replaces EF Core and
//! PostgreSQL, a settings-driven simulated PayGate replaces PayGate over
//! HTTP, and a notification outbox replaces SendGate.

mod schema;
mod seed;
mod store;

pub use store::{Outbox, PayGate, PayGateMode, Store, SystemClock};

#[cfg(test)]
mod tests;
