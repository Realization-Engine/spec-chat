//! Domain-owned boundaries. Infrastructure implements them; the domain
//! never names a storage, payment, or email technology.

use crate::model::{Address, Money, Order, OrderStatus, Pizza, Topping};
use crate::DomainError;

/// `contract OrderRepository`: `save` assigns a positive unique ID to a new
/// order (ID 0), stores the order and its items atomically and durably, and
/// returns the saved aggregate.
pub trait OrderRepository {
    fn save(&self, order: &Order) -> Result<Order, DomainError>;
    fn get_by_id(&self, id: u32) -> Result<Option<Order>, DomainError>;
    fn list(&self, status: Option<OrderStatus>) -> Result<Vec<Order>, DomainError>;
}

pub trait MenuRepository {
    fn pizzas(&self) -> Result<Vec<Pizza>, DomainError>;
    fn toppings(&self) -> Result<Vec<Topping>, DomainError>;
    fn pizza(&self, id: u32) -> Result<Option<Pizza>, DomainError>;
    /// Inserts when `pizza.id` is 0, otherwise updates. Never deletes.
    fn save_pizza(&self, pizza: &Pizza) -> Result<Pizza, DomainError>;
}

pub trait CustomerRepository {
    /// Finds the customer by email or creates one, records the delivery
    /// address, and returns the customer ID and the stored address.
    fn register(&self, email: &str, name: &str, phone: Option<&str>, address: &Address)
        -> Result<(u32, Address), DomainError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentFailure(pub String);

pub trait PaymentGateway {
    /// Returns the gateway's reference for the charge.
    fn charge(&self, order_id: u32, amount: Money, payment_method: &str) -> Result<String, PaymentFailure>;
    fn refund(&self, reference: &str, amount: Money) -> Result<(), PaymentFailure>;
}

pub trait Notifier {
    fn notify(&self, order: &Order, event: &str) -> Result<(), DomainError>;
}

pub trait Clock {
    /// UTC, formatted `YYYY-MM-DDTHH:MM:SSZ`.
    fn now(&self) -> String;
}
