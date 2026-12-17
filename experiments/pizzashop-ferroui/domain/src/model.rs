//! Enums and entities of PizzaShop.Domain.spec.md. Spec `double` prices are
//! held as integer cents ([`Money`]), per the `basePrice` rationale.

use crate::error::{invalid, DomainError};
use std::fmt;

macro_rules! spec_enum {
    ($name:ident { $($variant:ident: $description:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn name(self) -> &'static str {
                match self { $($name::$variant => stringify!($variant)),+ }
            }

            pub fn description(self) -> &'static str {
                match self { $($name::$variant => $description),+ }
            }

            pub fn parse(text: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.name().eq_ignore_ascii_case(text))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

spec_enum!(OrderStatus {
    Pending: "Order created but not yet confirmed",
    Confirmed: "Payment received, order queued for preparation",
    Preparing: "Kitchen staff are assembling the pizza",
    Baking: "Pizza is in the oven",
    Ready: "Pizza is boxed and awaiting pickup or delivery",
    OutForDelivery: "Driver has left with the order",
    Delivered: "Customer has received the order",
    Cancelled: "Order was cancelled before preparation",
});

spec_enum!(PizzaSize {
    Small: "10 inch, serves 1",
    Medium: "12 inch, serves 2",
    Large: "14 inch, serves 3",
    ExtraLarge: "18 inch, serves 4",
});

spec_enum!(CrustType {
    Thin: "Crispy thin crust",
    Classic: "Traditional hand-tossed",
    ThickCrust: "Deep dish style",
    Stuffed: "Cheese-stuffed crust",
});

spec_enum!(ToppingCategory {
    Meat: "Animal protein toppings",
    Vegetable: "Plant-based toppings",
    Cheese: "Additional cheese varieties",
    Sauce: "Sauce drizzles and bases",
});

impl OrderStatus {
    /// The lifecycle sequence, Pending through Delivered.
    pub const SEQUENCE: [OrderStatus; 7] = [
        OrderStatus::Pending,
        OrderStatus::Confirmed,
        OrderStatus::Preparing,
        OrderStatus::Baking,
        OrderStatus::Ready,
        OrderStatus::OutForDelivery,
        OrderStatus::Delivered,
    ];

    pub fn next(self) -> Option<OrderStatus> {
        let at = Self::SEQUENCE.iter().position(|status| *status == self)?;
        Self::SEQUENCE.get(at + 1).copied()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(pub i64);

impl Money {
    pub fn cents(self) -> i64 {
        self.0
    }
}

impl std::ops::Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        Money(iter.map(|money| money.0).sum())
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{sign}${}.{:02}", self.0.abs() / 100, self.0.abs() % 100)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Address {
    pub id: u32,
    pub street: String,
    pub city: String,
    pub state: String,
    pub zip_code: String,
}

impl Address {
    pub fn validate(&self) -> Result<(), DomainError> {
        require(&self.street, "Street is required.")?;
        require(&self.city, "City is required.")?;
        require(&self.state, "State is required.")?;
        if !is_zip(&self.zip_code) {
            return Err(invalid("ZIP code must be 12345 or 12345-6789."));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Customer {
    pub id: u32,
    pub email: String,
    pub name: String,
    pub phone: Option<String>,
    pub addresses: Vec<Address>,
}

impl Customer {
    pub fn validate(&self) -> Result<(), DomainError> {
        require(&self.name, "Name is required.")?;
        if !is_email(&self.email) {
            return Err(invalid("A valid email address is required."));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topping {
    pub id: u32,
    pub name: String,
    pub price: Money,
    pub category: ToppingCategory,
    pub is_available: bool,
}

impl Topping {
    pub fn validate(&self) -> Result<(), DomainError> {
        require(&self.name, "Topping name is required.")?;
        if !(50..=499).contains(&self.price.0) {
            return Err(invalid("Topping price must be between $0.50 and $4.99."));
        }
        Ok(())
    }
}

/// `refines Pizza as SpecialtyPizza`: a fixed recipe of toppings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Specialty {
    pub recipe_toppings: Vec<Topping>,
    pub is_signature: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pizza {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub base_price: Money,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub is_available: bool,
    pub specialty: Option<Specialty>,
}

impl Pizza {
    pub fn validate(&self) -> Result<(), DomainError> {
        require(&self.name, "Pizza name is required.")?;
        if !(599..=4999).contains(&self.base_price.0) {
            return Err(invalid("Base price must be between $5.99 and $49.99."));
        }
        if let Some(specialty) = &self.specialty {
            if specialty.recipe_toppings.len() < 2 {
                return Err(invalid("A specialty pizza needs at least two recipe toppings."));
            }
            if specialty.is_signature && specialty.recipe_toppings.len() < 4 {
                return Err(invalid("A signature pizza needs at least four recipe toppings."));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderItem {
    pub id: u32,
    pub pizza_id: u32,
    /// Kept so an order reads the same after the menu item is renamed.
    pub pizza_name: String,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub toppings: Vec<Topping>,
    pub quantity: u32,
    pub item_price: Money,
}

impl OrderItem {
    pub fn line_total(&self) -> Money {
        Money(self.item_price.0 * i64::from(self.quantity))
    }

    pub fn validate(&self) -> Result<(), DomainError> {
        if !(1..=20).contains(&self.quantity) {
            return Err(invalid("Quantity must be between 1 and 20."));
        }
        if self.item_price.0 <= 0 {
            return Err(invalid("Item price must be positive."));
        }
        if self.pizza_id == 0 {
            return Err(invalid("An item must reference a pizza."));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: u32,
    pub customer_id: u32,
    pub items: Vec<OrderItem>,
    pub status: OrderStatus,
    pub total_price: Money,
    pub delivery_address: Address,
    pub created_at: String,
    pub completed_at: Option<String>,
    pub cancellation_reason: Option<String>,
    /// Gateway reference of the charge, used to refund a cancelled order.
    pub payment_reference: Option<String>,
}

impl Order {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.items.is_empty() {
            return Err(invalid("An order needs at least one item."));
        }
        for item in &self.items {
            item.validate()?;
        }
        if self.total_price.0 <= 0 {
            return Err(invalid("Order total must be positive."));
        }
        if self.customer_id == 0 {
            return Err(invalid("An order must reference a customer."));
        }
        if self.status == OrderStatus::Delivered && self.completed_at.is_none() {
            return Err(invalid("A delivered order needs a completion time."));
        }
        if self.status == OrderStatus::Cancelled && self.cancellation_reason.is_none() {
            return Err(invalid("A cancelled order needs a reason."));
        }
        self.delivery_address.validate()
    }
}

fn require(value: &str, message: &str) -> Result<(), DomainError> {
    if value.trim().is_empty() { Err(invalid(message)) } else { Ok(()) }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `^[\w.-]+@[\w.-]+\.\w+$`
pub fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else { return false };
    let part = |s: &str| !s.is_empty() && s.chars().all(|c| is_word(c) || c == '.' || c == '-');
    let Some((host, tld)) = domain.rsplit_once('.') else { return false };
    part(local) && part(host) && !tld.is_empty() && tld.chars().all(is_word)
}

/// `^\d{5}(-\d{4})?$`
pub fn is_zip(text: &str) -> bool {
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    match text.split_once('-') {
        None => digits(text, 5),
        Some((head, tail)) => digits(head, 5) && digits(tail, 4),
    }
}
